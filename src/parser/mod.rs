pub mod json;
pub mod overrides;
pub mod types;
pub mod yaml;

pub use json::*;
pub use overrides::*;
pub use types::*;
pub use yaml::*;

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

/// Finds a locale translation file in precedence order: `.json`, `.yaml`, `.yml`.
pub fn find_locale_file(input_dir: &Path, locale: &str) -> Option<PathBuf> {
    ["json", "yaml", "yml"]
        .into_iter()
        .map(|ext| input_dir.join(format!("{}.{}", locale, ext)))
        .find(|path| path.exists())
}

/// Parses a `.json`, `.yaml`, or `.yml` translation file by extension.
pub fn parse_locale_file(path: &Path, locale: &str) -> Result<Vec<Translation>> {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") => parse_json_file(path, locale),
        Some("yaml") | Some("yml") => parse_yaml_file(path, locale),
        _ => bail!("Unsupported translation file: {}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_find_locale_file_precedence() {
        let temp_dir = TempDir::new().unwrap();
        assert!(find_locale_file(temp_dir.path(), "en").is_none());

        let yml = temp_dir.path().join("en.yml");
        fs::write(&yml, "hello: Hi\n").unwrap();
        assert_eq!(find_locale_file(temp_dir.path(), "en"), Some(yml));

        let yaml = temp_dir.path().join("en.yaml");
        fs::write(&yaml, "hello: Hi\n").unwrap();
        assert_eq!(find_locale_file(temp_dir.path(), "en"), Some(yaml));

        let json = temp_dir.path().join("en.json");
        fs::write(&json, "{\"hello\":\"Hi\"}").unwrap();
        assert_eq!(find_locale_file(temp_dir.path(), "en"), Some(json));
    }

    #[test]
    fn test_parse_locale_file_preserves_json_error_details() {
        let temp_dir = TempDir::new().unwrap();
        let json = temp_dir.path().join("en.json");
        fs::write(&json, "{ invalid }").unwrap();

        let err = parse_locale_file(&json, "en").unwrap_err().to_string();
        assert!(err.contains("Failed to parse JSON in:"));
        assert!(err.contains("Error at line"));
    }
}
