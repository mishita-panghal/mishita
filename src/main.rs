use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use mishita_panghal_chaudhary::model::SiteConfig;
use mishita_panghal_chaudhary::static_files::build_dist;

enum Command {
    Build,
    Check,
}

fn parse_command() -> Result<Command, String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        None | Some("build") => Ok(Command::Build),
        Some("check") => Ok(Command::Check),
        Some(other) => Err(format!(
            "Unknown command '{other}'. Expected 'build' or 'check'."
        )),
    }
}

fn main() {
    let command = match parse_command() {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(2);
        }
    };

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let config_path = root.join("content/site.toml");
    let raw = match fs::read_to_string(&config_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("error: failed to read {}: {err}", config_path.display());
            process::exit(1);
        }
    };

    let site = match SiteConfig::from_toml_str(&raw) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("error: failed to parse {}: {err}", config_path.display());
            process::exit(1);
        }
    };

    if let Err(errors) = site.validate(&root) {
        for err in errors {
            eprintln!("validation error: {err}");
        }
        process::exit(1);
    }

    match command {
        Command::Check => {
            println!(
                "Content and asset checks passed for '{}'.",
                site.baby.full_name
            );
        }
        Command::Build => {
            let dist = root.join("dist");
            if let Err(err) = build_dist(&site, &root, &dist) {
                eprintln!("error: failed to write {}: {err}", dist.display());
                process::exit(1);
            }
            println!(
                "Built static site for '{}' into {}.",
                site.baby.full_name,
                dist.display()
            );
        }
    }
}
