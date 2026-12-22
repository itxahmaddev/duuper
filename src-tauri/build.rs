fn main() {
    // Listing the commands here makes each one need an explicit permission.
    let commands = &[
        "app_get_version",
        "apps_list",
        "profiles_list",
        "profiles_create",
        "profiles_update",
        "profiles_launch",
        "profiles_stop",
        "profiles_delete",
        "profiles_size",
        "profiles_open_folder",
        "settings_get",
        "settings_acknowledge_tos",
    ];
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(commands));
    if let Err(error) = tauri_build::try_build(attributes) {
        panic!("tauri build script failed: {error:#}");
    }
}
