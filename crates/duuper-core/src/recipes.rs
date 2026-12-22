//! Declarative app recipes: load, validate and locate the installed executable.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{AppError, ErrorCode, Result};
use crate::model::{StrategyId, SupportLevel};

const SCHEMA: &str = include_str!("../recipe.schema.json");
const BUNDLED: [&str; 4] = [
    include_str!("../recipes/chrome.json"),
    include_str!("../recipes/discord.json"),
    include_str!("../recipes/telegram.json"),
    include_str!("../recipes/vscode.json"),
];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub homepage: Option<String>,
    #[serde(default)]
    pub detect: Detect,
    pub launch: Launch,
    pub support: SupportLevel,
    pub unsupported_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Detect {
    pub windows: Option<DetectSpec>,
    pub macos: Option<DetectSpec>,
    pub linux: Option<DetectSpec>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DetectSpec {
    pub exe_globs: Vec<String>,
    pub bundles: Vec<String>,
    pub binaries: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Launch {
    pub windows: Option<LaunchSpec>,
    pub macos: Option<LaunchSpec>,
    pub linux: Option<LaunchSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LaunchSpec {
    pub strategy: StrategyId,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

impl Recipe {
    /// Launch rules for the OS Duuper is running on.
    pub fn launch_spec(&self) -> Option<&LaunchSpec> {
        if cfg!(windows) {
            self.launch.windows.as_ref()
        } else if cfg!(target_os = "macos") {
            self.launch.macos.as_ref()
        } else {
            self.launch.linux.as_ref()
        }
    }

    fn detect_spec(&self) -> Option<&DetectSpec> {
        if cfg!(windows) {
            self.detect.windows.as_ref()
        } else if cfg!(target_os = "macos") {
            self.detect.macos.as_ref()
        } else {
            self.detect.linux.as_ref()
        }
    }

    /// Path of the real executable, if the app is installed.
    pub fn find_executable(&self) -> Option<PathBuf> {
        let spec = self.detect_spec()?;
        spec.exe_globs
            .iter()
            .find_map(|pattern| newest_match(&expand_env(pattern, |k| std::env::var(k).ok())?))
            .or_else(|| spec.bundles.iter().find_map(|b| bundle_executable(b)))
            .or_else(|| spec.binaries.iter().find_map(|b| on_path(b)))
    }
}

/// Parse and validate one recipe.
pub fn parse(text: &str) -> Result<Recipe> {
    let invalid = |m: String| AppError::new(ErrorCode::RecipeInvalid, m);
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| invalid(e.to_string()))?;
    let schema = serde_json::from_str(SCHEMA)?;
    let validator = jsonschema::validator_for(&schema).map_err(|e| invalid(e.to_string()))?;
    validator
        .validate(&value)
        .map_err(|e| invalid(format!("{e} at {}", e.instance_path())))?;
    serde_json::from_value(value).map_err(|e| invalid(e.to_string()))
}

/// Bundled recipes, overridden by user recipes with the same id.
/// An invalid recipe is skipped so the app still starts.
pub fn load(user_dir: &Path) -> Vec<Recipe> {
    let user = std::fs::read_dir(user_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| std::fs::read_to_string(p).ok());

    let mut by_id = BTreeMap::new();
    for text in BUNDLED.iter().map(|s| s.to_string()).chain(user) {
        match parse(&text) {
            Ok(recipe) => {
                by_id.insert(recipe.id.clone(), recipe);
            }
            Err(e) => eprintln!("skipping invalid recipe: {e}"),
        }
    }
    by_id.into_values().collect()
}

/// Expand `%VAR%`. Returns `None` if a variable is not set.
fn expand_env(pattern: &str, var: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut parts = pattern.split('%');
    let mut out = parts.next()?.to_string();
    while let Some(name) = parts.next() {
        out.push_str(&var(name)?);
        out.push_str(parts.next()?);
    }
    Some(out)
}

/// Compare paths so that `app-1.0.10` sorts after `app-1.0.9`.
fn natural_key(path: &Path) -> Vec<(String, u64)> {
    let text = path.to_string_lossy();
    let mut key = Vec::new();
    let mut rest = text.as_ref();
    while !rest.is_empty() {
        let start = rest
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(rest.len());
        let (word, tail) = rest.split_at(start);
        let end = tail
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(tail.len());
        let (digits, next) = tail.split_at(end);
        key.push((word.to_string(), digits.parse().unwrap_or(0)));
        rest = next;
    }
    key
}

fn newest_match(pattern: &str) -> Option<PathBuf> {
    glob::glob(pattern)
        .ok()?
        .flatten()
        .filter(|p| p.is_file())
        .max_by_key(|p| natural_key(p))
}

fn bundle_executable(bundle: &str) -> Option<PathBuf> {
    let contents = Path::new(bundle).join("Contents");
    let info = plist::Value::from_file(contents.join("Info.plist")).ok()?;
    let name = info
        .as_dictionary()?
        .get("CFBundleExecutable")?
        .as_string()?;
    let exe = contents.join("MacOS").join(name);
    exe.is_file().then_some(exe)
}

fn on_path(binary: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join(binary))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_recipes_are_valid() {
        for text in BUNDLED {
            parse(text).unwrap();
        }
    }

    #[test]
    fn rejects_dangerous_recipes() {
        let recipe = |launch: &str| {
            format!(
                r#"{{"schemaVersion":1,"id":"x","name":"X","support":"experimental","launch":{{"linux":{launch}}}}}"#
            )
        };
        for bad in [
            r#"{"strategy":"env","env":{"LD_PRELOAD":"/tmp/a.so"}}"#,
            r#"{"strategy":"env","env":{"NODE_OPTIONS":"--require x"}}"#,
            r#"{"strategy":"args","args":["{secret}"]}"#,
            r#"{"strategy":"shell"}"#,
        ] {
            assert!(parse(&recipe(bad)).is_err(), "{bad}");
        }
        assert!(parse(&recipe(r#"{"strategy":"args","args":["{dataDir}"]}"#)).is_ok());
    }

    #[test]
    fn expands_windows_variables() {
        let var = |k: &str| (k == "LOCALAPPDATA").then(|| "C:\\L".to_string());
        assert_eq!(
            expand_env("%LOCALAPPDATA%\\a.exe", var).as_deref(),
            Some("C:\\L\\a.exe")
        );
        assert_eq!(expand_env("%NOPE%\\a.exe", var), None);
    }

    #[test]
    fn picks_the_highest_version() {
        assert!(natural_key(Path::new("app-1.0.10/d")) > natural_key(Path::new("app-1.0.9/d")));
    }

    #[test]
    fn user_recipe_overrides_bundled() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(
            tmp.path().join("discord.json"),
            r#"{"schemaVersion":1,"id":"discord","name":"Mine","support":"experimental","launch":{"linux":{"strategy":"args"}}}"#,
        )
        .unwrap();
        std::fs::write(tmp.path().join("broken.json"), "{").unwrap();
        let all = load(tmp.path());
        assert_eq!(all.len(), BUNDLED.len());
        assert!(all.iter().any(|r| r.name == "Mine"));
    }
}
