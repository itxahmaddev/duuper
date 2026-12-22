use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{AppError, Result};

pub const SCHEMA_VERSION: u32 = 1;

/// Folder name and stable identifier of a clone. The only way to build one from
/// outside input is `TryFrom`, so a path can never be built from a raw string.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(try_from = "String", into = "String")]
#[ts(type = "string")]
pub struct ProfileId(String);

impl ProfileId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ProfileId {
    type Error = AppError;

    fn try_from(value: String) -> Result<Self> {
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let ok = (1..=63).contains(&value.len())
            && value.chars().all(allowed)
            && !value.starts_with('-');
        if ok {
            Ok(Self(value))
        } else {
            Err(AppError::invalid("invalid clone id"))
        }
    }
}

impl From<ProfileId> for String {
    fn from(id: ProfileId) -> Self {
        id.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum StrategyId {
    Args,
    Env,
    BundleCopy,
    Sandbox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SupportLevel {
    Supported,
    Experimental,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRef {
    pub recipe_id: String,
    pub exe_path: PathBuf,
}

/// Content of `profiles/<id>/profile.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub id: ProfileId,
    pub name: String,
    pub color: String,
    pub app_ref: AppRef,
    pub strategy: StrategyId,
    pub created_at: String,
    pub last_launched_at: Option<String>,
    #[serde(default)]
    pub notes: String,
}

/// A clone as shown in the UI.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileView {
    pub id: ProfileId,
    pub name: String,
    pub color: String,
    pub app_name: String,
    pub data_dir: String,
    pub running: bool,
    pub last_launched_at: Option<String>,
}

/// An app known through a recipe, whether or not it is installed.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppView {
    pub recipe_id: String,
    pub name: String,
    pub installed: bool,
    pub exe_path: Option<String>,
    pub support: SupportLevel,
    pub unsupported_reason: Option<String>,
    pub notes: Option<String>,
    pub homepage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Config {
    pub schema_version: u32,
    pub tos_acknowledged: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            tos_acknowledged: false,
        }
    }
}

/// Exactly what will be spawned. Pure data, so it is easy to test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub file: PathBuf,
    pub args: Vec<OsString>,
    pub env: BTreeMap<String, String>,
}
