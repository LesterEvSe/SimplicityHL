use std::fmt;

use clap::ValueEnum;
use simplicityhl::ast::{BitcoinJetHinter, CoreJetHinter, ElementsJetHinter, JetHinter};

pub const TARGET_HELP: &str = "Target platform for compilation: elements, bitcoin, or core";

#[derive(Clone, Copy, Debug, ValueEnum)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "lowercase")
)]
#[value(rename_all = "lowercase")]
pub enum Target {
    Elements,
    Bitcoin,
    Core,
}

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
    pub fn jet_hinter(self) -> Box<dyn JetHinter> {
        match self {
            Target::Elements => Box::new(ElementsJetHinter::new()),
            Target::Bitcoin => Box::new(BitcoinJetHinter::new()),
            Target::Core => Box::new(CoreJetHinter::new()),
        }
    }
}
