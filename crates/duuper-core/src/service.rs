//! The operations the UI can ask for.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::error::{AppError, ErrorCode, Result};
use crate::model::{
    AppRef, AppView, Config, LaunchPlan, Profile, ProfileId, ProfileView, SupportLevel,
    SCHEMA_VERSION,
};
use crate::paths::{create_private_dir, ensure_direct_child, Home};
use crate::process::{self, Processes};
use crate::recipes::{self, Recipe};
use crate::storage::{read_json, write_json_atomic};
use crate::strategy::{build_plan, Context};

/// How a clone folder gets removed. The app uses the OS trash; tests do not.
pub type Remover = fn(&Path) -> Result<()>;

pub fn move_to_trash(path: &Path) -> Result<()> {
    #[allow(unused_mut)]
    let mut context = trash::TrashContext::default();
    #[cfg(target_os = "macos")]
    {
        // The default asks Finder, which needs an automation permission.
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        context.set_delete_method(DeleteMethod::NsFileManager);
    }
    context
        .delete(path)
        .map_err(|e| AppError::new(ErrorCode::Io, format!("could not move to the trash: {e}")))
}

pub struct Duuper {
    home: Home,
    remover: Remover,
    /// Serialises writes so two commands cannot interleave.
    write_lock: Mutex<()>,
}

impl Duuper {
    pub fn new(home: Home, remover: Remover) -> Self {
        Self {
            home,
            remover,
            write_lock: Mutex::new(()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        // The guard protects no data, so a poisoned lock is safe to reuse.
        self.write_lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn recipes(&self) -> Vec<Recipe> {
        recipes::load(&self.home.user_recipes())
    }

    fn recipe(&self, id: &str) -> Result<Recipe> {
        self.recipes()
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, format!("no recipe named {id}")))
    }

    pub fn apps(&self) -> Vec<AppView> {
        self.recipes()
            .into_iter()
            .filter(|r| r.launch_spec().is_some())
            .map(|r| {
                let exe = r.find_executable();
                AppView {
                    installed: exe.is_some(),
                    exe_path: exe.map(|p| p.to_string_lossy().into_owned()),
                    recipe_id: r.id,
                    name: r.name,
                    support: r.support,
                    unsupported_reason: r.unsupported_reason,
                    notes: r.notes,
                    homepage: r.homepage,
                }
            })
            .collect()
    }

    pub fn config(&self) -> Result<Config> {
        let file = self.home.config_file();
        if file.exists() {
            read_json(&file)
        } else {
            Ok(Config::default())
        }
    }

    pub fn acknowledge_tos(&self) -> Result<Config> {
        let _guard = self.lock();
        let mut config = self.config()?;
        config.tos_acknowledged = true;
        write_json_atomic(&self.home.config_file(), &config)?;
        Ok(config)
    }

    /// All readable clones. A damaged one is skipped, not fatal.
    fn stored(&self) -> Result<Vec<Profile>> {
        let entries = match std::fs::read_dir(self.home.profiles()) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut profiles: Vec<Profile> = entries
            .flatten()
            .filter_map(|e| ProfileId::try_from(e.file_name().to_string_lossy().into_owned()).ok())
            .filter_map(|id| match self.load(&id) {
                Ok(p) => Some(p),
                Err(e) => {
                    eprintln!("skipping clone {}: {e}", id.as_str());
                    None
                }
            })
            .collect();
        profiles
            .sort_by(|a, b| (&a.app_ref.recipe_id, &a.name).cmp(&(&b.app_ref.recipe_id, &b.name)));
        Ok(profiles)
    }

    fn load(&self, id: &ProfileId) -> Result<Profile> {
        let file = self.home.profile_file(id);
        if !file.exists() {
            return Err(AppError::new(ErrorCode::NotFound, "clone not found"));
        }
        let profile: Profile = read_json(&file)?;
        if &profile.id != id {
            return Err(AppError::invalid("profile.json does not match its folder"));
        }
        Ok(profile)
    }

    fn save(&self, profile: &Profile) -> Result<()> {
        write_json_atomic(&self.home.profile_file(&profile.id), profile)
    }

    fn plan(&self, profile: &Profile, recipe: &Recipe, exe: &Path) -> Result<LaunchPlan> {
        let spec = recipe.launch_spec().ok_or_else(|| {
            AppError::new(ErrorCode::UnsupportedApp, "not supported on this system")
        })?;
        build_plan(
            spec,
            &Context {
                exe,
                data_dir: &self.home.data_dir(&profile.id),
                profile_id: &profile.id,
            },
        )
    }

    fn markers(&self, profile: &Profile) -> Result<Vec<Vec<String>>> {
        let recipe = self.recipe(&profile.app_ref.recipe_id)?;
        let plan = self.plan(profile, &recipe, &profile.app_ref.exe_path)?;
        Ok(process::markers(&plan, &self.home.data_dir(&profile.id)))
    }

    fn view(&self, profile: Profile, processes: &Processes) -> ProfileView {
        let running = self
            .markers(&profile)
            .is_ok_and(|m| !processes.find(&m).is_empty());
        let app_name = self
            .recipe(&profile.app_ref.recipe_id)
            .map_or_else(|_| profile.app_ref.recipe_id.clone(), |r| r.name);
        ProfileView {
            data_dir: self
                .home
                .data_dir(&profile.id)
                .to_string_lossy()
                .into_owned(),
            app_name,
            running,
            id: profile.id,
            name: profile.name,
            color: profile.color,
            last_launched_at: profile.last_launched_at,
        }
    }

    pub fn profiles(&self) -> Result<Vec<ProfileView>> {
        let processes = Processes::scan()?;
        Ok(self
            .stored()?
            .into_iter()
            .map(|p| self.view(p, &processes))
            .collect())
    }

    pub fn create(&self, recipe_id: &str, name: &str, color: &str) -> Result<ProfileView> {
        if !self.config()?.tos_acknowledged {
            return Err(AppError::invalid("accept the terms notice first"));
        }
        let _guard = self.lock();
        let recipe = self.recipe(recipe_id)?;
        if recipe.support == SupportLevel::Unsupported {
            return Err(AppError::new(
                ErrorCode::UnsupportedApp,
                recipe.unsupported_reason.unwrap_or_default(),
            ));
        }
        let strategy = recipe
            .launch_spec()
            .ok_or_else(|| {
                AppError::new(ErrorCode::UnsupportedApp, "not supported on this system")
            })?
            .strategy;
        let exe_path = recipe.find_executable().ok_or_else(|| {
            AppError::new(
                ErrorCode::AppNotFound,
                format!("{} is not installed", recipe.name),
            )
        })?;

        let existing = self.stored()?;
        let same_app: Vec<&Profile> = existing
            .iter()
            .filter(|p| p.app_ref.recipe_id == recipe.id)
            .collect();
        let taken = |n: &str| same_app.iter().any(|p| p.name.eq_ignore_ascii_case(n));
        let name = match name.trim() {
            "" => (1..)
                .map(|n| format!("Clone {n}"))
                .find(|n| !taken(n))
                .unwrap_or_default(),
            given => given.to_string(),
        };
        validate_name(&name)?;
        validate_color(color)?;
        if taken(&name) {
            return Err(AppError::invalid("a clone with this name already exists"));
        }

        let id = (1..)
            .map(|n| ProfileId::try_from(format!("{}-{n}", recipe.id)))
            .find(|id| {
                id.as_ref()
                    .map_or(true, |id| !self.home.profile(id).exists())
            })
            .unwrap_or_else(|| Err(AppError::invalid("no free clone id")))?;
        create_private_dir(&self.home.data_dir(&id))?;

        let profile = Profile {
            schema_version: SCHEMA_VERSION,
            id,
            name,
            color: color.to_string(),
            app_ref: AppRef {
                recipe_id: recipe.id,
                exe_path,
            },
            strategy,
            created_at: now(),
            last_launched_at: None,
            notes: String::new(),
        };
        self.save(&profile)?;
        Ok(self.view(profile, &Processes::scan()?))
    }

    pub fn update(&self, id: &ProfileId, name: &str, color: &str) -> Result<()> {
        let _guard = self.lock();
        let mut profile = self.load(id)?;
        let name = name.trim();
        validate_name(name)?;
        validate_color(color)?;
        if self.stored()?.iter().any(|p| {
            &p.id != id
                && p.app_ref.recipe_id == profile.app_ref.recipe_id
                && p.name.eq_ignore_ascii_case(name)
        }) {
            return Err(AppError::invalid("a clone with this name already exists"));
        }
        profile.name = name.to_string();
        profile.color = color.to_string();
        self.save(&profile)
    }

    /// Start a clone. Returns the process id, or `None` if it already runs.
    pub fn launch(&self, id: &ProfileId) -> Result<Option<u32>> {
        let _guard = self.lock();
        let mut profile = self.load(id)?;
        let recipe = self.recipe(&profile.app_ref.recipe_id)?;
        // Apps such as Discord move to a new folder on every update.
        let exe: PathBuf = recipe
            .find_executable()
            .unwrap_or_else(|| profile.app_ref.exe_path.clone());
        if !exe.is_file() {
            return Err(AppError::new(
                ErrorCode::AppNotFound,
                format!("{} is no longer installed", recipe.name),
            ));
        }
        let plan = self.plan(&profile, &recipe, &exe)?;
        let data_dir = self.home.data_dir(id);
        if !Processes::scan()?
            .find(&process::markers(&plan, &data_dir))
            .is_empty()
        {
            return Ok(None);
        }
        create_private_dir(&data_dir)?;
        let pid = process::spawn(&plan, &self.home.log_file(id))?;
        profile.app_ref.exe_path = exe;
        profile.last_launched_at = Some(now());
        self.save(&profile)?;
        Ok(Some(pid))
    }

    pub fn stop(&self, id: &ProfileId, force: bool) -> Result<()> {
        let markers = self.markers(&self.load(id)?)?;
        let processes = Processes::scan()?;
        processes.stop(&processes.find(&markers), force)
    }

    pub fn delete(&self, id: &ProfileId) -> Result<()> {
        let _guard = self.lock();
        let profile = self.load(id)?;
        // Fail closed: without markers we cannot know whether it is running.
        let markers = self.markers(&profile)?;
        if !Processes::scan()?.find(&markers).is_empty() {
            return Err(AppError::new(
                ErrorCode::ProfileRunning,
                "stop the clone before deleting it",
            ));
        }
        let folder = self.home.profile(id);
        ensure_direct_child(&self.home.profiles(), &folder)?;
        (self.remover)(&folder)
    }

    /// Folder of an existing clone, for "Open folder".
    pub fn data_dir(&self, id: &ProfileId) -> Result<PathBuf> {
        self.load(id)?;
        Ok(self.home.data_dir(id))
    }

    /// Size of a clone in bytes. Symlinks are not followed.
    pub fn size(&self, id: &ProfileId) -> Result<u64> {
        self.load(id)?;
        Ok(folder_size(&self.home.profile(id)))
    }
}

fn folder_size(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((e.path(), e.metadata().ok()?)))
        .map(|(path, meta)| {
            if meta.is_dir() {
                folder_size(&path)
            } else {
                meta.len()
            }
        })
        .sum()
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

fn validate_name(name: &str) -> Result<()> {
    let ok = (1..=40).contains(&name.chars().count()) && !name.chars().any(char::is_control);
    ok.then_some(())
        .ok_or_else(|| AppError::invalid("the name must be 1 to 40 characters"))
}

fn validate_color(color: &str) -> Result<()> {
    let ok = color
        .strip_prefix('#')
        .is_some_and(|h| h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()));
    ok.then_some(())
        .ok_or_else(|| AppError::invalid("the color must look like #6aa8ff"))
}
