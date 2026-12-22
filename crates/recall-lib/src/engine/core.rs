use std::thread::Scope;

use flume::{Receiver, Selector, Sender};
use libmpv2::{
    Error as MpvError, Format as MpvFormat, Mpv, MpvError as MpvErrorCode,
    events::{Event as MpvEvent, PropertyData as MpvPropertyData},
    mpv_error,
};
use snafu::{ResultExt, Snafu};

use crate::app::model::status::{MuteStatus, PlayStatus};

#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    LoadFile { path: String },
    TogglePlayStatus,
    SetTimePosition { percentage: f64 },
    ShiftTimePosition { seconds: f64 },
    SetVolume { percentage: f64 },
    ShiftVolume { percentage: f64 },
    ToggleMute,
}

#[derive(Debug, Clone, PartialEq)]
enum EngineInternalCommand {
    Main(EngineCommand),
    Wakeup,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EngineEvent {
    FileStarted,
    PlayStatusChanged { status: PlayStatus },
    TimePositionChanged { percentage: f64 },
    VolumeChanged { percentage: f64 },
    MuteStatusChanged { status: MuteStatus },
}

pub struct EngineCore {
    core: Mpv,
    events_tx: Sender<Result<EngineEvent, RunEngineCoreError>>,
}

impl EngineCore {
    const PROP_ID_PAUSE: u64 = 1;
    const PROP_ID_PERCENT_POS: u64 = 2;
    const PROP_ID_VOLUME: u64 = 3;
    const PROP_ID_MUTE: u64 = 4;

    pub fn spawn<'scope, 'env>(
        scope: &'scope Scope<'scope, 'env>,
        commands_rx: Receiver<EngineCommand>,
        events_tx: Sender<Result<EngineEvent, RunEngineCoreError>>,
    ) -> Result<(), NewEngineCoreError> {
        let (wakeup_tx, wakeup_rx) = flume::bounded(1);

        let engine = Self::new(wakeup_tx, events_tx)?;

        scope.spawn(move || {
            while let Ok(command) = Selector::new()
                .recv(&commands_rx, |res| res.map(EngineInternalCommand::Main))
                .recv(&wakeup_rx, |_| Ok(EngineInternalCommand::Wakeup))
                .wait()
            {
                match command {
                    EngineInternalCommand::Main(command) => engine.dispatch(command),
                    EngineInternalCommand::Wakeup => {
                        while let Some(mpv_event) = engine.core.wait_event(0.0) {
                            if let Some(event) = engine.map_event(mpv_event) {
                                let _ = engine.events_tx.try_send(event);
                            }
                        }
                    }
                }
            }
        });

        Ok(())
    }

    fn new(
        wakeup_tx: Sender<()>,
        events_tx: Sender<Result<EngineEvent, RunEngineCoreError>>,
    ) -> Result<Self, NewEngineCoreError> {
        let mut core = Mpv::with_initializer(|init| {
            init.set_property("vo", "null")?;
            Ok(())
        })
        .context(CreateSnafu)?;

        core.disable_deprecated_events().context(CreateSnafu)?;

        core.observe_property("pause", MpvFormat::Flag, Self::PROP_ID_PAUSE)
            .context(ObservePropertySnafu { property: "pause" })?;
        core.observe_property("percent-pos", MpvFormat::Double, Self::PROP_ID_PERCENT_POS)
            .context(ObservePropertySnafu {
                property: "percent-pos",
            })?;
        core.observe_property("volume", MpvFormat::Double, Self::PROP_ID_VOLUME)
            .context(ObservePropertySnafu { property: "volume" })?;
        core.observe_property("mute", MpvFormat::Flag, Self::PROP_ID_MUTE)
            .context(ObservePropertySnafu { property: "mute" })?;

        core.set_wakeup_callback(move || wakeup_tx.try_send(()).unwrap_or_default());

        Ok(Self { core, events_tx })
    }

    fn dispatch(&self, command: EngineCommand) {
        let res = match &command {
            EngineCommand::LoadFile { path } => self.core.command("loadfile", &[path]),
            EngineCommand::TogglePlayStatus => self.core.command("cycle", &["pause"]),
            EngineCommand::SetTimePosition { percentage } => self
                .core
                .command("seek", &[&percentage.to_string(), "absolute-percent"]),
            EngineCommand::ShiftTimePosition { seconds } => self
                .core
                .command("seek", &[&seconds.to_string(), "relative"]),
            EngineCommand::SetVolume { percentage } => {
                self.core.set_property("volume", *percentage)
            }
            EngineCommand::ShiftVolume { percentage } => self
                .core
                .command("add", &["volume", &percentage.to_string()]),
            EngineCommand::ToggleMute => self.core.command("cycle", &["mute"]),
        };
        if let Err(err) = res {
            let event = Err(err).context(InvalidCommandSnafu { command });
            let _ = self.events_tx.try_send(event);
        }
    }

    fn map_event(
        &self,
        mpv_event: Result<MpvEvent<'_>, MpvError>,
    ) -> Option<Result<EngineEvent, RunEngineCoreError>> {
        match mpv_event {
            Ok(MpvEvent::StartFile) => Some(Ok(EngineEvent::PlayStatusChanged {
                status: PlayStatus::Playing,
            })),
            Ok(MpvEvent::EndFile(_)) => Some(Ok(EngineEvent::PlayStatusChanged {
                status: PlayStatus::Stopped,
            })),
            Ok(MpvEvent::PropertyChange { name, change, .. }) => match (name, change) {
                ("pause", MpvPropertyData::Flag(is_paused)) => {
                    Some(Ok(EngineEvent::PlayStatusChanged {
                        status: if is_paused {
                            PlayStatus::Paused
                        } else {
                            PlayStatus::Playing
                        },
                    }))
                }
                ("percent-pos", MpvPropertyData::Double(percentage)) => {
                    Some(Ok(EngineEvent::TimePositionChanged { percentage }))
                }
                ("volume", MpvPropertyData::Double(percentage)) => {
                    Some(Ok(EngineEvent::VolumeChanged { percentage }))
                }
                ("mute", MpvPropertyData::Flag(is_muted)) => {
                    Some(Ok(EngineEvent::MuteStatusChanged {
                        status: if is_muted {
                            MuteStatus::Muted
                        } else {
                            MuteStatus::Unmuted
                        },
                    }))
                }
                _ => None,
            },
            Ok(_) => None,
            Err(MpvError::Raw(
                code @ (mpv_error::LoadingFailed
                | mpv_error::NothingToPlay
                | mpv_error::UnknownFormat),
            )) => Some(LoadFileSnafu { code }.fail()),
            Err(err) => Some(Err(err).context(UnknownSnafu)),
        }
    }
}

#[derive(Snafu, Debug, Clone, PartialEq, Eq)]
pub enum NewEngineCoreError {
    #[snafu(display("failed to create player engine"))]
    Create { source: MpvError },
    #[snafu(display("failed to enable observation for property {property}"))]
    ObserveProperty {
        property: &'static str,
        source: MpvError,
    },
}

#[derive(Snafu, Debug, Clone, PartialEq)]
pub enum RunEngineCoreError {
    #[snafu(display("sent an invalid command to player engine (command {command:?})"))]
    InvalidCommand {
        command: EngineCommand,
        source: MpvError,
    },
    #[snafu(display("failed to load file (mpv error {code})"))]
    LoadFile { code: MpvErrorCode },
    #[snafu(display("unknown player engine error occurred"))]
    Unknown { source: MpvError },
}
