mod core;
mod error;
mod output;
mod target;

use std::path::PathBuf;

use clap::Parser;
use simplicityhl::UnstableFeature;

pub use self::core::Inputs;
use self::target::{Target, TARGET_HELP};

#[derive(Debug, Parser)]
#[command(
    name = env!("CARGO_BIN_NAME"),
    about = "\
        Compile the given SimplicityHL program and print the resulting Simplicity base64 string.\n\
        If a SimplicityHL witness is provided, then use it to satisfy the program (requires \
        feature 'serde' to be enabled)."
)]
pub struct Cli {
    /// SimplicityHL program file to build
    #[arg(value_name = "PROGRAM_FILE")]
    prog_file: PathBuf,

    /// Link a dependency, optionally scoped to a specific module (e.g., --dep ./libs/merkle:math=./libs/math)
    #[arg(long = "dep", value_name = "[CONTEXT:]ALIAS=PATH")]
    dependencies: Vec<String>,

    /// Project root for resolving `crate::` imports (defaults to the entry file's directory)
    #[arg(long, value_name = "PROJECT_ROOT")]
    project_root: Option<PathBuf>,

    /// File containing the witness data
    #[cfg(feature = "serde")]
    #[arg(long = "wit", short = 'w', value_name = "WITNESS_FILE")]
    wit_file: Option<PathBuf>,

    /// File containing the arguments data
    #[cfg(feature = "serde")]
    #[arg(long = "args", short = 'a', value_name = "ARGUMENTS_FILE")]
    args_file: Option<PathBuf>,

    /// Include debug symbols in the output
    #[arg(long)]
    debug: bool,

    /// Output in JSON
    #[cfg(feature = "serde")]
    #[arg(long)]
    pub json: bool,

    /// Additional ABI .simf contract types
    #[arg(long)]
    abi: bool,

    #[arg(
        long = "unstable-feature",
        short = 'Z',
        value_name = "FEATURE",
        help = UnstableFeature::help_message()
    )]
    unstable_features: Vec<UnstableFeature>,

    #[arg(
        long,
        short,
        value_enum,
        default_value_t = Target::Elements,
        hide_possible_values = true,
        help = TARGET_HELP
    )]
    target: Target,
}
