//! Create, launch, stop and delete two clones of a fake app.

use std::path::Path;
use std::time::{Duration, Instant};

use duuper_core::model::ProfileId;
use duuper_core::paths::Home;
use duuper_core::{Duuper, ErrorCode};

fn remove(path: &Path) -> Result<(), duuper_core::AppError> {
    Ok(std::fs::remove_dir_all(path)?)
}

fn wait_until(mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(20), "timed out");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn two_clones_run_side_by_side() {
    let tmp = tempfile::tempdir().unwrap();
    let recipes = tmp.path().join("recipes").join("user");
    std::fs::create_dir_all(&recipes).unwrap();

    let exe = serde_json::json!([glob_literal(env!("CARGO_BIN_EXE_fake_app"))]);
    let detect = serde_json::json!({ "exeGlobs": exe });
    let launch = serde_json::json!({ "strategy": "args", "args": ["--user-data-dir={dataDir}"] });
    let recipe = serde_json::json!({
        "schemaVersion": 1, "id": "fake", "name": "Fake", "support": "experimental",
        "detect": { "windows": detect, "linux": detect },
        "launch": { "windows": launch, "linux": launch, "macos": launch },
    });
    let mut recipe = recipe;
    // macOS finds apps through bundles, so give it a minimal one.
    if cfg!(target_os = "macos") {
        let bundle = tmp.path().join("Fake.app").join("Contents");
        std::fs::create_dir_all(bundle.join("MacOS")).unwrap();
        std::fs::copy(
            env!("CARGO_BIN_EXE_fake_app"),
            bundle.join("MacOS").join("fake"),
        )
        .unwrap();
        std::fs::write(
            bundle.join("Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>fake</string></dict></plist>"#,
        )
        .unwrap();
        recipe["detect"] =
            serde_json::json!({ "macos": { "bundles": [tmp.path().join("Fake.app")] } });
    }
    std::fs::write(recipes.join("fake.json"), recipe.to_string()).unwrap();

    let duuper = Duuper::new(Home::new(tmp.path().to_path_buf()), remove);
    assert!(
        duuper.create("fake", "Work", "#112233").is_err(),
        "terms first"
    );
    duuper.acknowledge_tos().unwrap();

    let work = duuper.create("fake", "Work", "#112233").unwrap();
    let home = duuper.create("fake", "", "#445566").unwrap();
    assert_eq!(work.id.as_str(), "fake-1");
    assert_eq!(home.id.as_str(), "fake-2");
    assert_eq!(home.name, "Clone 1");
    assert!(
        duuper.create("fake", "work", "#112233").is_err(),
        "duplicate name"
    );

    duuper.launch(&work.id).unwrap().expect("started");
    duuper.launch(&home.id).unwrap().expect("started");
    let running = |id: &ProfileId| {
        duuper
            .profiles()
            .unwrap()
            .iter()
            .any(|p| &p.id == id && p.running)
    };
    wait_until(|| running(&work.id) && running(&home.id));
    wait_until(|| Path::new(&work.data_dir).join("argv.txt").exists());
    assert_eq!(duuper.launch(&work.id).unwrap(), None, "no second copy");
    assert_eq!(
        duuper.delete(&work.id).unwrap_err().code,
        ErrorCode::ProfileRunning
    );

    duuper.stop(&work.id, true).unwrap();
    wait_until(|| !running(&work.id));
    assert!(
        running(&home.id),
        "stopping one clone leaves the other alone"
    );

    duuper.stop(&home.id, true).unwrap();
    wait_until(|| !running(&home.id));
    duuper.delete(&work.id).unwrap();
    assert_eq!(duuper.profiles().unwrap().len(), 1);
}

/// Escape glob metacharacters so a build path is matched literally.
fn glob_literal(path: &str) -> String {
    path.replace('[', "[[]")
}
