//! 📸️ The plans of the driver stages: the component pass plan of a source image projected to its origin, the independent singleton selections of a plan and the component pass boundary a later stage implements.
//! @see 🗺️pass-plan/🦀️.rs

#[path = "🗺️pass-plan/🦀️.rs"]
pub mod pass_plan;
#[path = "🧭️authority/🦀️.rs"]
pub mod authority;
#[path = "🏁️completion/🦀️.rs"]
pub mod completion;
#[path = "🧭️closure/🦀️.rs"]
pub mod closure;
#[path = "🧩️component-pass/🦀️.rs"]
pub mod component_pass;

use crate::{Json, Refusal, Stop};
use pass_plan::admission::canonical;
use pass_plan::{component_pass_plan, discover, LeanPolicy, Pass, Plan, PlanInput, SourceTree};
use semio_plugin_describe_emitter::contract::Mode;
use semio_plugin_describe_emitter::path::{relative, resolve};
use std::collections::BTreeMap;

/// 🗺️ Discovers the selected component plan in a source image and projects its paths to the origin.
pub fn component_snapshot_plan(tree: &dyn SourceTree, origin: &str, root: &str, plugin_ids: Option<&[String]>, mode: Mode, policy: &LeanPolicy, cancelled: &dyn Fn() -> bool) -> Result<Plan, Stop> {
    let (origin, root) = (resolve(origin), resolve(root));
    let workspaces = discover(tree, &root, None, cancelled)?;
    let plan = component_pass_plan(&PlanInput { root: &root, plugin_ids, mode, workspaces: &workspaces, groups: None, inventory_complete: true }, policy)?;
    let outside = || Refusal::plain("Component plan must remain inside its source image", "Der Komponentenplan muss innerhalb seines Quellabbilds bleiben");
    let to_origin = |path: &str| -> Result<String, Refusal> {
        let distance = relative(&root, path);
        if distance == ".." || distance.starts_with("../") || distance.starts_with('/') { return Err(outside()); }
        Ok(resolve(&format!("{origin}/{distance}")))
    };
    let passes = plan.passes.iter().map(|pass| Ok(Pass {
        manifest: to_origin(&pass.manifest)?,
        packages: pass.packages.iter().map(|row| Ok(pass_plan::Package { name: row.name.clone(), manifest: to_origin(&row.manifest)? })).collect::<Result<_, Refusal>>()?,
        ..pass.clone()
    })).collect::<Result<_, Refusal>>()?;
    Ok(Plan { passes })
}

/// 🧩️ Whether a plan has no jobs and no stage dependencies: its passes stand alone.
pub fn independent(plan: &Json) -> bool {
    plan.get("jobs").map_or(true, |jobs| jobs.as_array().is_empty()) && plan.get("stageAfter").map_or(true, |rows| rows.entries().iter().all(|(_, row)| row.as_array().is_empty()))
}

fn passes(plan: &Json) -> &[Json] { plan.get("passes").map(Json::as_array).unwrap_or(&[]) }

/// 🧩️ Projects a full independent component plan to exact singleton selections in pass order; `select` plans one selection of plugin ids.
pub fn independent_component_selections(ids: &[String], select: &dyn Fn(&[String]) -> Json) -> Result<Vec<Vec<String>>, Refusal> {
    let refuse = |en: String, de: String| Refusal::plain(en, de);
    let full = select(ids);
    if ids.is_empty() || !independent(&full) { return Err(refuse("Nonempty independent component plan required".into(), "Nicht leerer unabhängiger Komponentenplan erforderlich".into())); }
    let mut by_pass: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in ids {
        let selection = vec![id.clone()];
        let single = select(&selection);
        let rows = passes(&single);
        if !independent(&single) || rows.len() != 1 || rows[0].get("packages").map(Json::as_array).map(<[Json]>::len) != Some(1) { return Err(refuse(format!("Independent singleton component plan required: {id}"), format!("Unabhängiger Einzelkomponentenplan erforderlich: {id}"))); }
        if by_pass.insert(canonical(&rows[0]), selection).is_some() { return Err(refuse("Duplicate singleton component plan".into(), "Doppelter Einzelkomponentenplan".into())); }
    }
    let mut ordered = Vec::new();
    for pass in passes(&full) {
        for package in pass.get("packages").map(Json::as_array).unwrap_or(&[]) {
            let mut single = pass.clone();
            single.set("packages", Json::arr([package.clone()]));
            let selection = by_pass.remove(&canonical(&single)).ok_or_else(|| refuse("Singleton component plan differs from full plan".into(), "Der Einzelkomponentenplan weicht vom vollständigen Plan ab".into()))?;
            ordered.push(selection);
        }
    }
    if !by_pass.is_empty() { return Err(refuse("Incomplete independent component plan".into(), "Unvollständiger unabhängiger Komponentenplan".into())); }
    Ok(ordered)
}
