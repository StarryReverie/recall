use std::thread::Scope;

use flume::{Receiver, Selector, Sender};
use libmpv2::{
    Error as MpvError, Mpv, MpvError as MpvErrorCode, events::Event as MpvEvent, mpv_error,
};
use snafu::{ResultExt, Snafu};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineCommand {
    LoadFile(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EngineInternalCommand {
    Main(EngineCommand),
    Wakeup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {}

pub struct EngineCore {
    core: Mpv,
    events_tx: Sender<Result<EngineEvent, RunEngineCoreError>>,
}

impl EngineCore {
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
        .context(NewEngineCoreSnafu)?;

        core.disable_deprecated_events()
            .context(NewEngineCoreSnafu)?;

        core.set_wakeup_callback(move || wakeup_tx.try_send(()).unwrap_or_default());

        Ok(Self { core, events_tx })
    }

    fn dispatch(&self, command: EngineCommand) {
        let res = match command {
            EngineCommand::LoadFile(path) => self
                .core
                .command("loadfile", &[&path])
                .context(InvalidCommandSnafu),
        };
        if let Err(err) = res {
            let _ = self.events_tx.try_send(Err(err));
        }
    }

    fn map_event(
        &self,
        mpv_event: Result<MpvEvent<'_>, MpvError>,
    ) -> Option<Result<EngineEvent, RunEngineCoreError>> {
        match mpv_event {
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
#[snafu(display("failed to initialize player engine"))]
pub struct NewEngineCoreError {
    source: MpvError,
}

#[derive(Snafu, Debug, Clone, PartialEq, Eq)]
pub enum RunEngineCoreError {
    #[snafu(display("sent an invalid command to player engine"))]
    InvalidCommand { source: MpvError },
    #[snafu(display("failed to load file (mpv error {code})"))]
    LoadFile { code: MpvErrorCode },
    #[snafu(display("unknown player engine error occurred"))]
    Unknown { source: MpvError },
}
