use std::fs;
use std::io;
use std::path::Path;

use crate::model::SiteConfig;
use crate::render;

/// Builds the complete static output directory (`./dist`) from `SiteConfig` and `assets/`.
pub fn build_dist(site: &SiteConfig, project_root: &Path, dist_dir: &Path) -> io::Result<()> {
    if dist_dir.exists() {
        fs::remove_dir_all(dist_dir)?;
    }
    fs::create_dir_all(dist_dir)?;

    fs::write(dist_dir.join("index.html"), render::render_index(site))?;
    fs::write(dist_dir.join("404.html"), render::render_not_found(site))?;
    fs::write(
        dist_dir.join("robots.txt"),
        render_robots_txt(site.privacy.noindex),
    )?;
    fs::write(
        dist_dir.join("_headers"),
        render_cloudflare_headers(site.privacy.noindex),
    )?;

    let src_assets = project_root.join("assets");
    let dst_assets = dist_dir.join("assets");
    copy_dir_recursive(&src_assets, &dst_assets)?;

    Ok(())
}

/// Generates `robots.txt` matching the site's indexing preference.
pub fn render_robots_txt(noindex: bool) -> String {
    if noindex {
        "User-agent: *\nDisallow: /\n".to_string()
    } else {
        "User-agent: *\nAllow: /\n".to_string()
    }
}

/// Generates Cloudflare Workers Static Assets `_headers` rules.
pub fn render_cloudflare_headers(noindex: bool) -> String {
    let mut out = String::from(
        "/*\n  X-Content-Type-Options: nosniff\n  X-Frame-Options: DENY\n  Referrer-Policy: strict-origin-when-cross-origin\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n",
    );
    if noindex {
        out.push_str("  X-Robots-Tag: noindex, nofollow\n");
    }
    out.push_str("\n/assets/*\n  Cache-Control: public, max-age=86400\n");
    out
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let target = dst.join(&name);
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::tempdir;

    use super::*;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn site_toml_validates_and_builds_dist() {
        let root = workspace_root();
        let raw = fs::read_to_string(root.join("content/site.toml"))
            .expect("content/site.toml should exist");
        let site = SiteConfig::from_toml_str(&raw).expect("site.toml should parse");
        site.validate(&root)
            .expect("site.toml should validate cleanly");

        let tmp = tempdir().expect("tempdir");
        let dist = tmp.path().join("dist");
        build_dist(&site, &root, &dist).expect("build_dist should succeed");

        let index_html = fs::read_to_string(dist.join("index.html")).expect("index.html");
        let not_found_html = fs::read_to_string(dist.join("404.html")).expect("404.html");
        let robots_txt = fs::read_to_string(dist.join("robots.txt")).expect("robots.txt");
        let headers = fs::read_to_string(dist.join("_headers")).expect("_headers");

        assert!(index_html.contains("Mishita Panghal Chaudhary"));
        assert!(index_html.contains("hi, im mishita. welcome to my first year."));
        assert!(index_html.contains(r#"name="robots" content="noindex, nofollow""#));
        assert!(index_html.contains("<dialog"));
        assert!(index_html.contains(r#"closedby="any""#));
        assert!(index_html.contains("watering-can-btn"));
        assert!(not_found_html.contains("back to studio home"));
        assert!(robots_txt.contains("Disallow: /"));
        assert!(headers.contains("X-Robots-Tag: noindex, nofollow"));
        assert!(dist.join("assets/styles.css").is_file());
        assert!(dist.join("assets/app.js").is_file());
        assert!(
            dist.join("assets/fonts/pixelify-sans-latin-400-normal.woff2")
                .is_file()
        );
        assert!(dist.join(&site.baby.hero_image).is_file());
        assert!(dist.join(&site.baby.portrait_image).is_file());
    }

    #[test]
    fn public_privacy_allows_crawlers_and_drops_x_robots_header() {
        let robots = render_robots_txt(false);
        let headers = render_cloudflare_headers(false);
        assert!(robots.contains("Allow: /"));
        assert!(!robots.contains("Disallow: /"));
        assert!(!headers.contains("X-Robots-Tag"));
    }
}
