mod cli;

use clap::{Arg, ArgAction, Command};
use simplicityhl::UnstableFeature;

use crate::cli::{Inputs, Target, TARGET_HELP};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command = {
        Command::new(env!("CARGO_BIN_NAME"))
            .about(
                "\
                Compile the given SimplicityHL program and print the resulting Simplicity base64 string.\n\
                If a SimplicityHL witness is provided, then use it to satisfy the program (requires \
                feature 'serde' to be enabled).\
                ",
            )
            .arg(
                Arg::new("prog_file")
                    .required(true)
                    .value_name("PROGRAM_FILE")
                    .action(ArgAction::Set)
                    .help("SimplicityHL program file to build"),
            )
            .arg(
                Arg::new("dependencies")
                    .long("dep")
                    .value_name("[CONTEXT:]ALIAS=PATH")
                    .action(ArgAction::Append)
                    .help("Link a dependency, optionally scoped to a specific module (e.g., --dep ./libs/merkle:math=./libs/math)"),
            )
            .arg(
                Arg::new("project_root")
                    .long("project-root")
                    .value_name("PROJECT_ROOT")
                    .action(ArgAction::Set)
                    .help(
                        "Project root for resolving `crate::` imports (defaults to the entry file's directory)",
                    ),
            )
            .arg(
                Arg::new("wit_file")
                    .long("wit")
                    .short('w')
                    .value_name("WITNESS_FILE")
                    .action(ArgAction::Set)
                    .help("File containing the witness data"),
            )
            .arg(
                Arg::new("args_file")
                    .long("args")
                    .short('a')
                    .value_name("ARGUMENTS_FILE")
                    .action(ArgAction::Set)
                    .help("File containing the arguments data"),
            )
            .arg(
                Arg::new("debug")
                    .long("debug")
                    .action(ArgAction::SetTrue)
                    .help("Include debug symbols in the output"),
            )
            .arg(
                Arg::new("json")
                    .long("json")
                    .action(ArgAction::SetTrue)
                    .help("Output in JSON"),
            )
            .arg(
                Arg::new("abi")
                    .long("abi")
                    .action(ArgAction::SetTrue)
                    .help("Additional ABI .simf contract types"),
            )
            .arg(
                Arg::new("unstable_features")
                    .long("unstable-feature")
                    .short('Z')
                    .value_name("FEATURE")
                    .action(ArgAction::Append)
                    .value_parser(clap::value_parser!(UnstableFeature))
                    .help(simplicityhl::UnstableFeature::help_message()),
            )
            .arg(
                Arg::new("target")
                    .long("target")
                    .short('t')
                    .value_name("TARGET")
                    .default_value("elements")
                    .action(ArgAction::Set)
                    .value_parser(clap::value_parser!(Target))
                    .hide_possible_values(true)
                    .help(TARGET_HELP),
            )
    };

    let matches = command.get_matches();
    let output = Inputs::load(&matches)?.compile()?;

    if matches.get_flag("json") {
        #[cfg(not(feature = "serde"))]
        {
            return Err(
                "Program was compiled without the 'serde' feature and cannot output JSON.".into(),
            );
        }

        #[cfg(feature = "serde")]
        {
            println!("{}", serde_json::to_string(&output)?);
            return Ok(());
        }
    }

    println!("{}", output);

    Ok(())
}
