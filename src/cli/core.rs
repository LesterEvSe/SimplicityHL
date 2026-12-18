use std::io;
use std::path::Path;
use std::sync::Arc;

use base64::display::Base64Display;
use base64::engine::general_purpose::STANDARD;
use clap::ArgMatches;
use simplicityhl::error::should_color;
use simplicityhl::resolution::{DependencyMap, DependencyMapBuilder};
use simplicityhl::source::{CanonPath, CanonSourceFile};
use simplicityhl::version::SimcDirective;
#[cfg(feature = "serde")]
use simplicityhl::UnresolvedValues;
use simplicityhl::{Arguments, TemplateAst, UnstableFeature, UnstableFeatures};

use super::error::CliError;
use super::output::Output;
use super::target::Target;

pub struct Inputs {
    source: CanonSourceFile,
    dependencies: DependencyMap,
    unstable_features: UnstableFeatures,
    target: Target,
    debug: bool,
    abi: bool,
    #[cfg(feature = "serde")]
    arguments: Option<UnresolvedValues>,
    #[cfg(feature = "serde")]
    witness: Option<UnresolvedValues>,
}

impl Inputs {
    pub fn load(matches: &ArgMatches) -> Result<Self, CliError> {
        #[cfg(not(feature = "serde"))]
        if matches.contains_id("args_file") {
            return Err(CliError::Message(
                "Program was compiled without the 'serde' feature and cannot process .args files."
                    .to_string(),
            ));
        }
        #[cfg(not(feature = "serde"))]
        if matches.contains_id("wit_file") {
            return Err(CliError::Message(
                "Program was compiled without the 'serde' feature and cannot process .wit files."
                    .to_string(),
            ));
        }

        let prog_file = matches.get_one::<String>("prog_file").unwrap();
        let main_path = CanonPath::canonicalize(Path::new(prog_file))?;
        let main_text = read_file(main_path.as_path())?;
        // Entry file only; deps are still version-checked in the driver, just not warned.
        if let Some(warning) = SimcDirective::missing_warning(&main_text) {
            eprintln!("Warning: {warning}");
        }

        let root = project_root(
            &main_path,
            matches.get_one::<String>("project_root").map(Path::new),
        )?;
        let dependencies: Vec<String> = matches
            .get_many::<String>("dependencies")
            .unwrap_or_default()
            .cloned()
            .collect();
        let unstable_features = matches
            .get_many::<UnstableFeature>("unstable_features")
            .unwrap_or_default()
            .copied();
        let target = *matches
            .get_one::<Target>("target")
            .expect("target argument should have a default value");

        Ok(Self {
            dependencies: load_dependencies(&dependencies, root)?,
            source: CanonSourceFile::new(main_path, Arc::from(main_text)),
            unstable_features: UnstableFeatures::new(unstable_features),
            target,
            debug: matches.get_flag("debug"),
            abi: matches.get_flag("abi"),
            #[cfg(feature = "serde")]
            arguments: matches
                .get_one::<String>("args_file")
                .map(|path| read_values(Path::new(path)))
                .transpose()?,
            #[cfg(feature = "serde")]
            witness: matches
                .get_one::<String>("wit_file")
                .map(|path| read_values(Path::new(path)))
                .transpose()?,
        })
    }

    pub fn compile(self) -> Result<Output, CliError> {
        let template = match TemplateAst::new_with_dep(
            self.source,
            &self.dependencies,
            &self.unstable_features,
            self.target.jet_hinter(),
        ) {
            Ok(template) => template,
            Err(diagnostics) => {
                let stderr = io::stderr();
                let with_color = should_color(&stderr);
                let mut lock = stderr.lock();

                diagnostics
                    .render(with_color, &mut lock)
                    .expect("writing to stderr");
                std::process::exit(1);
            }
        };

        #[cfg(feature = "serde")]
        let arguments: Arguments = self
            .arguments
            .map(|values| values.resolve(template.parameters()))
            .transpose()?
            .unwrap_or_default();
        #[cfg(not(feature = "serde"))]
        let arguments = Arguments::default();

        let compiled = template.instantiate(arguments, self.debug)?;

        #[cfg(feature = "serde")]
        let witness = self
            .witness
            .map(|values| values.resolve(compiled.witness_types()))
            .transpose()?;
        #[cfg(not(feature = "serde"))]
        let witness = None;

        let (program_bytes, witness_bytes) = match witness {
            Some(witness) => {
                let satisfied = compiled.satisfy(witness)?;
                let (program, witness) = satisfied.redeem().to_vec_with_witness();
                (program, Some(witness))
            }
            None => (compiled.commit().to_vec_without_witness(), None),
        };

        let abi_meta = if self.abi {
            Some(compiled.generate_abi_meta()?)
        } else {
            None
        };

        Ok(Output {
            program: Base64Display::new(&program_bytes, &STANDARD).to_string(),
            witness: witness_bytes.map(|bytes| Base64Display::new(&bytes, &STANDARD).to_string()),
            abi_meta,
            cmr: compiled.commit().cmr().to_string(),
            compiler_version: compiled.compiler_version(),
            target: self.target,
        })
    }
}

fn project_root(main_path: &CanonPath, explicit: Option<&Path>) -> Result<CanonPath, CliError> {
    let root = match explicit {
        Some(root) => CanonPath::canonicalize(root)?,
        None => main_path
            .as_path()
            .parent()
            .and_then(|parent| CanonPath::canonicalize(parent).ok())
            .ok_or(CliError::UnknownProjectRoot)?,
    };

    if !main_path.starts_with(&root) {
        return Err(CliError::EntryOutsideRoot {
            entry: main_path.as_path().to_path_buf(),
            root: root.as_path().to_path_buf(),
        });
    }

    Ok(root)
}

fn load_dependencies(args: &[String], root: CanonPath) -> Result<DependencyMap, CliError> {
    let mut builder = DependencyMapBuilder::new();

    for arg in args {
        let (left_side, path) = arg
            .split_once('=')
            .ok_or_else(|| CliError::InvalidDependency(arg.clone()))?;

        // Use the right most `:` because on Windows, there might be a drive letter, e.g. C:\
        let (context, alias) = match left_side.rsplit_once(':') {
            Some((context, alias)) => (CanonPath::canonicalize(Path::new(context))?, alias),
            // Without a context, the dependency is visible from the whole project.
            None => (root.clone(), left_side),
        };

        let target = CanonPath::canonicalize(Path::new(path))?;
        builder.add_dependency(context, alias.to_string(), target);
    }

    builder.build(root).map_err(CliError::Dependencies)
}

fn read_file(path: &Path) -> Result<String, CliError> {
    std::fs::read_to_string(path).map_err(|source| CliError::ReadFile {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(feature = "serde")]
fn read_values(path: &Path) -> Result<UnresolvedValues, CliError> {
    serde_json::from_str(&read_file(path)?).map_err(|source| CliError::ParseValues {
        path: path.to_path_buf(),
        source,
    })
}
