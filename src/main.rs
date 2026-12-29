use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use mishita::model::SiteConfig;
use mishita::static_files::build_dist;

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

/// Prefers `cwd` when invoked inside a project checkout so moving directories never breaks cached builds.
fn resolve_project_root(cwd: Option<&Path>, manifest_dir: &Path) -> PathBuf {
    if let Some(dir) = cwd
        && dir.join("content/site.toml").is_file()
    {
        return dir.to_path_buf();
    }
    manifest_dir.to_path_buf()
}

fn main() {
    let command = match parse_command() {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(2);
        }
    };

    let cwd = env::current_dir().ok();
    let root = resolve_project_root(cwd.as_deref(), Path::new(env!("CARGO_MANIFEST_DIR")));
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

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn prefers_cwd_with_site_toml_over_manifest_dir() {
        let cwd_tmp = tempdir().expect("tempdir");
        fs::create_dir_all(cwd_tmp.path().join("content")).expect("content dir");
        fs::write(cwd_tmp.path().join("content/site.toml"), "").expect("site.toml");

        let fallback = Path::new("/nonexistent/old/path");
        assert_eq!(
            resolve_project_root(Some(cwd_tmp.path()), fallback),
            cwd_tmp.path()
        );
    }

    #[test]
    fn falls_back_to_manifest_dir_when_cwd_lacks_site_toml() {
        let empty_tmp = tempdir().expect("tempdir");
        let fallback = Path::new("/manifest/path");
        assert_eq!(
            resolve_project_root(Some(empty_tmp.path()), fallback),
            fallback
        );
    }
}
