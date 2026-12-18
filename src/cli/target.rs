use std::fmt;
use std::str::FromStr;

use simplicityhl::ast::{BitcoinJetHinter, CoreJetHinter, ElementsJetHinter, JetHinter};

#[derive(Clone, Debug)]
pub enum Target {
    Elements,
    Bitcoin,
    Core,
}

pub struct TargetParseError(String);

impl fmt::Debug for TargetParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for TargetParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for TargetParseError {}

pub const TARGET_HELP: &str = "Target platform for compilation: elements, bitcoin, or core";

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::Elements => f.write_str("elements"),
            Target::Bitcoin => f.write_str("bitcoin"),
            Target::Core => f.write_str("core"),
        }
    }
}

impl Target {
    /// Constructs the jet hinter for this compilation target.
    pub fn jet_hinter(&self) -> Box<dyn JetHinter> {
        match self {
            Target::Elements => Box::new(ElementsJetHinter::new()),
            Target::Bitcoin => Box::new(BitcoinJetHinter::new()),
            Target::Core => Box::new(CoreJetHinter::new()),
        }
    }
}

impl FromStr for Target {
    type Err = TargetParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "elements" => Ok(Target::Elements),
            "bitcoin" => Ok(Target::Bitcoin),
            "core" => Ok(Target::Core),
            _ => Err(TargetParseError(format!(
                "Unknown target: {}. Use one of: elements, bitcoin or core",
                s
            ))),
        }
    }
}
