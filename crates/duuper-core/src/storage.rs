use std::io::Write;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::{AppError, ErrorCode, Result};
use crate::model::SCHEMA_VERSION;

/// Write through a temp file on the same volume, sync, then rename.
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| AppError::new(ErrorCode::PathOutsideHome, "file has no parent folder"))?;
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut tmp, value)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| AppError::from(e.error))?;
    Ok(())
}

/// Read a versioned file. Files from a newer Duuper are refused, never rewritten.
/// Migrations will run here once a second schema version exists.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let version = value
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64);
    if version.is_some_and(|v| v > u64::from(SCHEMA_VERSION)) {
        return Err(AppError::invalid(
            "this file was written by a newer version; update Duuper",
        ));
    }
    Ok(serde_json::from_value(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Config;

    #[test]
    fn round_trips_and_refuses_newer_files() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("config.json");
        write_json_atomic(&file, &Config::default()).unwrap();
        assert!(!read_json::<Config>(&file).unwrap().tos_acknowledged);

        std::fs::write(&file, r#"{"schemaVersion":99,"tosAcknowledged":true}"#).unwrap();
        assert!(read_json::<Config>(&file).is_err());
    }
}
