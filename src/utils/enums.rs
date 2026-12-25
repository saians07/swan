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
