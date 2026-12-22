//! Spawn clones, find their processes and stop them. Never through a shell.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::{Command, Stdio};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

use crate::error::{AppError, ErrorCode, Result};
use crate::model::LaunchPlan;

/// Start the app detached, so it keeps running when Duuper quits.
pub fn spawn(plan: &LaunchPlan, log: &Path) -> Result<u32> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let out = OpenOptions::new().create(true).append(true).open(log)?;
    let mut command = Command::new(&plan.file);
    command
        .args(&plan.args)
        .envs(&plan.env)
        .stdin(Stdio::null())
        .stdout(Stdio::from(out.try_clone()?))
        .stderr(Stdio::from(out));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    let mut child = command.spawn().map_err(|e| {
        AppError::new(
            ErrorCode::SpawnFailed,
            format!("{} could not start: {e}", plan.file.display()),
        )
    })?;
    let pid = child.id();
    // Reap the child so it does not linger as a zombie on Unix.
    std::thread::spawn(move || child.wait());
    Ok(pid)
}

/// The argument groups that identify one clone on a process command line:
/// every planned argument that mentions the data folder, plus the flag before
/// it when the folder is passed as a separate value.
pub fn markers(plan: &LaunchPlan, data_dir: &Path) -> Vec<Vec<String>> {
    let dir = data_dir.to_string_lossy();
    let args: Vec<_> = plan.args.iter().map(|a| a.to_string_lossy()).collect();
    args.iter()
        .enumerate()
        .filter(|(_, a)| a.contains(dir.as_ref()))
        .map(|(i, a)| {
            let flag = (i > 0 && a == &dir).then(|| args[i - 1].to_string());
            flag.into_iter().chain([a.to_string()]).collect()
        })
        .collect()
}

fn matches(cmd: &[String], markers: &[Vec<String>]) -> bool {
    !markers.is_empty()
        && markers
            .iter()
            .all(|group| cmd.windows(group.len()).any(|w| w == group.as_slice()))
}

/// A snapshot of the running processes.
pub struct Processes(System);

impl Processes {
    pub fn scan() -> Result<Self> {
        let mut system = System::new().map_err(|e| {
            AppError::new(
                ErrorCode::Io,
                format!("cannot read the running processes: {e}"),
            )
        })?;
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
        );
        Ok(Self(system))
    }

    /// Processes of a clone: those matching its markers and all their children.
    pub fn find(&self, markers: &[Vec<String>]) -> HashSet<Pid> {
        let all = || {
            self.0
                .processes()
                .iter()
                .filter(|(_, p)| p.thread_kind().is_none())
        };
        let mut found: HashSet<Pid> = all()
            .filter(|(_, p)| {
                let cmd: Vec<String> = p
                    .cmd()
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect();
                matches(&cmd, markers)
            })
            .map(|(pid, _)| *pid)
            .collect();
        loop {
            let children: Vec<Pid> = all()
                .filter(|(pid, p)| {
                    !found.contains(pid) && p.parent().is_some_and(|x| found.contains(&x))
                })
                .map(|(pid, _)| *pid)
                .collect();
            if children.is_empty() {
                return found;
            }
            found.extend(children);
        }
    }

    /// Ask the processes to close, or kill them when `force` is set.
    pub fn stop(&self, pids: &HashSet<Pid>, force: bool) -> Result<()> {
        for pid in pids {
            let Some(process) = self.0.process(*pid) else {
                continue;
            };
            if cfg!(windows) {
                taskkill(pid.as_u32(), force)?;
            } else if force {
                process.kill();
            } else {
                process.kill_with(Signal::Term);
            }
        }
        Ok(())
    }
}

/// Windows has no SIGTERM; `taskkill` without `/F` asks windows to close.
/// A process that already exited, or has no window, makes it exit non-zero,
/// which is fine: the UI then offers Force stop.
fn taskkill(pid: u32, force: bool) -> Result<()> {
    let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut command = Command::new(Path::new(&system_root).join("System32\\taskkill.exe"));
    command
        .args(["/PID", &pid.to_string(), "/T"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if force {
        command.arg("/F");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.status()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn matching_needs_the_flag_not_just_the_folder() {
        let plan = LaunchPlan {
            file: "tg".into(),
            args: ["-many", "-workdir", "/d/data"].map(Into::into).to_vec(),
            env: BTreeMap::new(),
        };
        let m = markers(&plan, Path::new("/d/data"));
        assert!(matches(
            &strings(&["tg", "-many", "-workdir", "/d/data"]),
            &m
        ));
        assert!(!matches(&strings(&["editor", "/d/data"]), &m));
        assert!(!matches(&strings(&["tg", "-workdir", "/d/data2"]), &m));
        assert!(!matches(&strings(&["tg"]), &[]));
    }
}
