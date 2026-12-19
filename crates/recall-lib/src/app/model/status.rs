#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayStatus {
    Playing,
    Paused,
    Stopped,
}

impl PlayStatus {
    pub fn toggle(self) -> Self {
        match self {
            Self::Playing => Self::Paused,
            Self::Paused => Self::Playing,
            Self::Stopped => Self::Playing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    None,
    Cycle,
    Single,
}

impl RepeatMode {
    pub fn switch(self) -> Self {
        match self {
            Self::None => Self::Cycle,
            Self::Cycle => Self::Single,
            Self::Single => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderMode {
    Sequential,
    Random,
}

impl OrderMode {
    pub fn switch(self) -> Self {
        match self {
            Self::Sequential => Self::Random,
            Self::Random => Self::Sequential,
        }
    }
}
