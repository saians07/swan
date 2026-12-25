/// Connection state of the Garuda trading app.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GarudaStatus {
    Active,
    Down,
}

/// Currency used to display amounts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Currency {
    Idr,
    Usd,
}

impl Currency {
    pub const ALL: [Self; 2] = [Self::Idr, Self::Usd];

    pub fn code(self) -> &'static str {
        match self {
            Self::Idr => "IDR",
            Self::Usd => "USD",
        }
    }
}

/// Language used for the interface.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Language {
    #[default]
    Indonesian,
    English,
}

impl Language {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Indonesian => "id-ID",
            Self::English => "en-US",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "id-ID" => Some(Self::Indonesian),
            "en-US" => Some(Self::English),
            _ => None,
        }
    }

    /// The language's name in that language.
    pub fn name(self) -> &'static str {
        match self {
            Self::Indonesian => "Bahasa Indonesia",
            Self::English => "English",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Indonesian => Self::English,
            Self::English => Self::Indonesian,
        }
    }
}
