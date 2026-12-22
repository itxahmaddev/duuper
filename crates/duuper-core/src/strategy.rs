//! Turn a recipe's launch rules into an exact argv. No IO happens here.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use crate::error::{AppError, ErrorCode, Result};
use crate::model::{LaunchPlan, ProfileId, StrategyId};
use crate::recipes::LaunchSpec;

pub struct Context<'a> {
    pub exe: &'a Path,
    pub data_dir: &'a Path,
    pub profile_id: &'a ProfileId,
}

pub fn build_plan(spec: &LaunchSpec, ctx: &Context<'_>) -> Result<LaunchPlan> {
    if spec.strategy != StrategyId::Args {
        return Err(AppError::new(
            ErrorCode::UnsupportedApp,
            "this isolation method is not implemented yet",
        ));
    }
    let args = spec
        .args
        .iter()
        .map(|a| substitute(a, ctx))
        .collect::<Result<Vec<_>>>()?;
    let env = spec
        .env
        .iter()
        .map(|(k, v)| {
            Ok((
                k.clone(),
                substitute(v, ctx)?.to_string_lossy().into_owned(),
            ))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    Ok(LaunchPlan {
        file: ctx.exe.to_path_buf(),
        args,
        env,
    })
}

/// Replace allow-listed tokens inside one argv item. Replacement is a single
/// pass, so braces in a user's folder name are never expanded again.
fn substitute(item: &str, ctx: &Context<'_>) -> Result<OsString> {
    let bad = || AppError::new(ErrorCode::RecipeInvalid, format!("bad token in {item:?}"));
    let mut out = OsString::new();
    let mut rest = item;
    while let Some(start) = rest.find('{') {
        out.push(&rest[..start]);
        let end = rest[start..].find('}').ok_or_else(bad)? + start;
        match &rest[start + 1..end] {
            "dataDir" => out.push(ctx.data_dir),
            "profileId" => out.push(ctx.profile_id.as_str()),
            _ => return Err(bad()),
        }
        rest = &rest[end + 1..];
    }
    out.push(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes;

    fn plan(args: &[&str], data_dir: &str) -> Result<LaunchPlan> {
        let spec = LaunchSpec {
            strategy: StrategyId::Args,
            args: args.iter().map(|s| s.to_string()).collect(),
            env: BTreeMap::new(),
        };
        let id = ProfileId::try_from("discord-1".to_string()).unwrap();
        build_plan(
            &spec,
            &Context {
                exe: Path::new("app"),
                data_dir: Path::new(data_dir),
                profile_id: &id,
            },
        )
    }

    #[test]
    fn exact_argv_survives_shell_metacharacters() {
        let dir = "/home/a b/& calc; $(x) {home}/data";
        let got = plan(&["--user-data-dir={dataDir}", "-many"], dir).unwrap();
        assert_eq!(
            got.args,
            [format!("--user-data-dir={dir}").as_str(), "-many"]
        );
    }

    #[test]
    fn unknown_tokens_are_refused() {
        assert!(plan(&["{nope}"], "/d").is_err());
        assert!(plan(&["{dataDir"], "/d").is_err());
    }

    #[test]
    fn every_bundled_recipe_uses_the_data_dir() {
        for recipe in recipes::load(Path::new("does-not-exist")) {
            let spec = recipe.launch_spec().unwrap();
            assert!(
                spec.args.iter().any(|a| a.contains("{dataDir}")),
                "{}",
                recipe.id
            );
        }
    }
}
