use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

/// Root configuration loaded from `content/site.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct SiteConfig {
    pub site: SiteMeta,
    pub privacy: PrivacySettings,
    pub baby: BabyProfile,
    pub birth_stats: Vec<StatItem>,
    pub favorites: Vec<FavoriteItem>,
    pub milestones: Vec<Milestone>,
    pub gallery: Vec<GalleryItem>,
    pub wishes: Vec<Wish>,
}

/// Top-level page title, subtitle, and footer copy.
#[derive(Debug, Clone, Deserialize)]
pub struct SiteMeta {
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub footer_note: String,
    #[serde(default)]
    pub base_url: Option<String>,
}

/// Search-indexing privacy defaults for the keepsake site.
#[derive(Debug, Clone, Deserialize)]
pub struct PrivacySettings {
    pub noindex: bool,
}

/// Core baby profile shown in the hero and story section.
#[derive(Debug, Clone, Deserialize)]
pub struct BabyProfile {
    pub full_name: String,
    pub nickname: String,
    pub birthday_badge: String,
    pub hero_greeting: String,
    pub birth_date_iso: String,
    pub birth_date_display: String,
    pub name_meaning: String,
    pub story_intro: String,
    pub hero_image: String,
    pub hero_image_alt: String,
    pub portrait_image: String,
    pub portrait_image_alt: String,
    #[serde(default = "default_true")]
    pub portrait_monochrome: bool,
}

fn default_true() -> bool {
    true
}

/// Key-value birth or first-year summary card.
#[derive(Debug, Clone, Deserialize)]
pub struct StatItem {
    pub label: String,
    pub value: String,
    pub detail: String,
}

/// First-year favorite entry.
#[derive(Debug, Clone, Deserialize)]
pub struct FavoriteItem {
    pub category: String,
    pub item: String,
    pub note: String,
}

/// Single monthly milestone card.
#[derive(Debug, Clone, Deserialize)]
pub struct Milestone {
    pub month: u8,
    pub quarter: u8,
    pub title: String,
    pub date_label: String,
    pub highlight: String,
    pub badge: String,
}

/// Gallery item displayed in the photo grid and lightbox dialog.
#[derive(Debug, Clone, Deserialize)]
pub struct GalleryItem {
    pub title: String,
    pub category: String,
    pub caption: String,
    pub date_label: String,
    pub image: String,
    pub alt: String,
}

/// Family blessing or birthday wish card.
#[derive(Debug, Clone, Deserialize)]
pub struct Wish {
    pub author: String,
    pub relation: String,
    pub message: String,
}

impl SiteConfig {
    /// Parses a `SiteConfig` from raw TOML text.
    pub fn from_toml_str(raw: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(raw)
    }

    /// Validates structural invariants and checks that referenced local asset paths exist.
    pub fn validate(&self, project_root: &Path) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        check_non_empty(&self.site.title, "site.title", &mut errors);
        check_non_empty(&self.baby.full_name, "baby.full_name", &mut errors);
        check_non_empty(&self.baby.nickname, "baby.nickname", &mut errors);
        check_non_empty(&self.baby.hero_greeting, "baby.hero_greeting", &mut errors);
        check_non_empty(
            &self.baby.hero_image_alt,
            "baby.hero_image_alt",
            &mut errors,
        );
        check_non_empty(
            &self.baby.portrait_image_alt,
            "baby.portrait_image_alt",
            &mut errors,
        );

        if let Some(base_url) = &self.site.base_url {
            let trimmed = base_url.trim();
            if !trimmed.is_empty()
                && !trimmed.starts_with("https://")
                && !trimmed.starts_with("http://")
            {
                errors.push(format!(
                    "site.base_url ('{trimmed}') must start with https:// or http://"
                ));
            }
        }

        if !is_valid_iso_date(&self.baby.birth_date_iso) {
            errors.push(format!(
                "baby.birth_date_iso must be YYYY-MM-DD, got '{}'",
                self.baby.birth_date_iso
            ));
        }

        check_asset_path(
            &self.baby.hero_image,
            "baby.hero_image",
            project_root,
            &mut errors,
        );
        check_asset_path(
            &self.baby.portrait_image,
            "baby.portrait_image",
            project_root,
            &mut errors,
        );

        let mut seen_months = HashSet::new();
        for milestone in &self.milestones {
            if !(1..=12).contains(&milestone.month) {
                errors.push(format!(
                    "milestone month {} must be between 1 and 12",
                    milestone.month
                ));
            }
            if !seen_months.insert(milestone.month) {
                errors.push(format!("duplicate milestone month {}", milestone.month));
            }
            if !(1..=4).contains(&milestone.quarter) {
                errors.push(format!(
                    "milestone month {} quarter {} must be between 1 and 4",
                    milestone.month, milestone.quarter
                ));
            }
        }

        for (idx, photo) in self.gallery.iter().enumerate() {
            let field = format!("gallery[{idx}].image");
            check_asset_path(&photo.image, &field, project_root, &mut errors);
            check_non_empty(&photo.alt, &format!("gallery[{idx}].alt"), &mut errors);
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

fn check_non_empty(value: &str, field: &str, errors: &mut Vec<String>) {
    if value.trim().is_empty() {
        errors.push(format!("{field} must not be empty"));
    }
}

fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let year_ok = value[0..4].chars().all(|c| c.is_ascii_digit());
    let month: u32 = match value[5..7].parse() {
        Ok(m) => m,
        Err(_) => return false,
    };
    let day: u32 = match value[8..10].parse() {
        Ok(d) => d,
        Err(_) => return false,
    };
    year_ok && (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn check_asset_path(rel_path: &str, field: &str, project_root: &Path, errors: &mut Vec<String>) {
    if !rel_path.starts_with("assets/") || rel_path.contains("..") {
        errors.push(format!(
            "{field} ('{rel_path}') must stay inside 'assets/' without '..'"
        ));
        return;
    }
    let full = project_root.join(rel_path);
    if !full.is_file() {
        errors.push(format!(
            "{field} references missing file '{}'",
            full.display()
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn rejects_invalid_iso_dates() {
        assert!(is_valid_iso_date("2025-12-28"));
        assert!(!is_valid_iso_date("2025-13-01"));
        assert!(!is_valid_iso_date("28-12-2025"));
        assert!(!is_valid_iso_date("2025-00-10"));
    }

    #[test]
    fn validate_catches_bad_paths_and_duplicate_months() {
        let root = workspace_root();
        let raw = std::fs::read_to_string(root.join("content/site.toml"))
            .expect("content/site.toml should exist");
        let mut site = SiteConfig::from_toml_str(&raw).expect("valid toml");

        site.baby.hero_image = "assets/../secret.svg".to_string();
        site.site.base_url = Some("mishita.pages.dev".to_string());
        site.milestones[1].month = site.milestones[0].month;
        site.milestones[1].quarter = 9;

        let errs = site
            .validate(&root)
            .expect_err("expected validation failures");
        assert!(
            errs.iter()
                .any(|e| e.contains("must stay inside 'assets/'"))
        );
        assert!(
            errs.iter()
                .any(|e| e.contains("must start with https:// or http://"))
        );
        assert!(errs.iter().any(|e| e.contains("duplicate milestone month")));
        assert!(errs.iter().any(|e| e.contains("must be between 1 and 4")));
    }
}
