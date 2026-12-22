use std::path::{Path, PathBuf};

use crate::error::{AppError, ErrorCode, Result};
use crate::model::ProfileId;

/// Layout of the Duuper home folder.
#[derive(Debug, Clone)]
pub struct Home(PathBuf);

impl Home {
    pub fn new(root: PathBuf) -> Self {
        Self(root)
    }

    /// `$DUUPER_HOME` if set, otherwise `~/Duuper`.
    pub fn resolve() -> Result<Self> {
        if let Some(path) = std::env::var_os("DUUPER_HOME").filter(|v| !v.is_empty()) {
            return Ok(Self::new(path.into()));
        }
        let home = dirs::home_dir()
            .ok_or_else(|| AppError::new(ErrorCode::Io, "cannot find your home folder"))?;
        Ok(Self::new(home.join("Duuper")))
    }

    pub fn config_file(&self) -> PathBuf {
        self.0.join("config.json")
    }

    pub fn user_recipes(&self) -> PathBuf {
        self.0.join("recipes").join("user")
    }

    pub fn profiles(&self) -> PathBuf {
        self.0.join("profiles")
    }

    pub fn profile(&self, id: &ProfileId) -> PathBuf {
        self.profiles().join(id.as_str())
    }

    pub fn profile_file(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("profile.json")
    }

    pub fn data_dir(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("data")
    }

    pub fn log_file(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("logs").join("launch.log")
    }
}

/// Create a folder that only the current user can read (Unix).
pub fn create_private_dir(path: &Path) -> Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    Ok(())
}

/// Refuse anything that is not a real folder directly inside `root`.
pub fn ensure_direct_child(root: &Path, target: &Path) -> Result<()> {
    let outside = || {
        AppError::new(
            ErrorCode::PathOutsideHome,
            "refusing to touch a folder outside the profiles folder",
        )
    };
    if std::fs::symlink_metadata(target)?.file_type().is_symlink() {
        return Err(outside());
    }
    let root = root.canonicalize()?;
    if target.canonicalize()?.parent() != Some(root.as_path()) {
        return Err(outside());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_ids() {
        for bad in ["", "..", "../x", "a/b", "a\\b", "-a", "A", "a b"] {
            assert!(ProfileId::try_from(bad.to_string()).is_err(), "{bad:?}");
        }
        assert!(ProfileId::try_from("discord-1".to_string()).is_ok());
    }

    #[test]
    fn only_direct_children_pass() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("profiles");
        std::fs::create_dir_all(root.join("a").join("b")).unwrap();
        assert!(ensure_direct_child(&root, &root.join("a")).is_ok());
        assert!(ensure_direct_child(&root, &root.join("a").join("b")).is_err());
        assert!(ensure_direct_child(&root, &root).is_err());
        assert!(ensure_direct_child(&root, tmp.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_profile() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("profiles");
        std::fs::create_dir_all(root.join("real")).unwrap();
        std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
        assert!(ensure_direct_child(&root, &root.join("link")).is_err());
    }
}
