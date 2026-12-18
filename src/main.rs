mod cli;

use clap::Parser;

use crate::cli::{Cli, Inputs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let output = Inputs::load(&cli)?.compile()?;

    #[cfg(feature = "serde")]
    if cli.json {
        println!("{}", serde_json::to_string(&output)?);
        return Ok(());
    }

    println!("{output}");

    Ok(())
}
