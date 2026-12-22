//! Thin IPC layer: parse input, call the core on a blocking thread.

use std::sync::Arc;

use duuper_core::model::{AppView, Config, ProfileId, ProfileView};
use duuper_core::{AppError, Duuper, ErrorCode};
use tauri::State;

type Core<'a> = State<'a, Arc<Duuper>>;
type Result<T> = std::result::Result<T, AppError>;

async fn blocking<T: Send + 'static>(
    core: &Core<'_>,
    work: impl FnOnce(&Duuper) -> Result<T> + Send + 'static,
) -> Result<T> {
    let core = Arc::clone(core.inner());
    tauri::async_runtime::spawn_blocking(move || work(&core))
        .await
        .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))?
}

#[tauri::command]
pub fn app_get_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub async fn apps_list(core: Core<'_>) -> Result<Vec<AppView>> {
    blocking(&core, |c| Ok(c.apps())).await
}

#[tauri::command]
pub async fn profiles_list(core: Core<'_>) -> Result<Vec<ProfileView>> {
    blocking(&core, Duuper::profiles).await
}

#[tauri::command]
pub async fn profiles_create(
    core: Core<'_>,
    recipe_id: String,
    name: String,
    color: String,
) -> Result<ProfileView> {
    blocking(&core, move |c| c.create(&recipe_id, &name, &color)).await
}

#[tauri::command]
pub async fn profiles_update(
    core: Core<'_>,
    id: ProfileId,
    name: String,
    color: String,
) -> Result<()> {
    blocking(&core, move |c| c.update(&id, &name, &color)).await
}

#[tauri::command]
pub async fn profiles_launch(core: Core<'_>, id: ProfileId) -> Result<Option<u32>> {
    blocking(&core, move |c| c.launch(&id)).await
}

#[tauri::command]
pub async fn profiles_stop(core: Core<'_>, id: ProfileId, force: bool) -> Result<()> {
    blocking(&core, move |c| c.stop(&id, force)).await
}

#[tauri::command]
pub async fn profiles_delete(core: Core<'_>, id: ProfileId) -> Result<()> {
    blocking(&core, move |c| c.delete(&id)).await
}

#[tauri::command]
pub async fn profiles_size(core: Core<'_>, id: ProfileId) -> Result<u64> {
    blocking(&core, move |c| c.size(&id)).await
}

#[tauri::command]
pub async fn profiles_open_folder(core: Core<'_>, id: ProfileId) -> Result<()> {
    blocking(&core, move |c| {
        tauri_plugin_opener::open_path(c.data_dir(&id)?, None::<&str>)
            .map_err(|e| AppError::new(ErrorCode::Io, e.to_string()))
    })
    .await
}

#[tauri::command]
pub async fn settings_get(core: Core<'_>) -> Result<Config> {
    blocking(&core, Duuper::config).await
}

#[tauri::command]
pub async fn settings_acknowledge_tos(core: Core<'_>) -> Result<Config> {
    blocking(&core, Duuper::acknowledge_tos).await
}
