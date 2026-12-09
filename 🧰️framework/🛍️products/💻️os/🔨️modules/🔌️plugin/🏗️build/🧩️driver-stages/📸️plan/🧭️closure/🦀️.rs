//! 🧭️ The planning of a component closure run: where its source comes from, which workspaces its snapshot lock is scoped to, what `components describe` and `components iterate` select and the line each prints.

use super::authority::{require_retained_component_build, RetainedBuild};
use super::independent;
use super::pass_plan::{component_pass_plan, discover, LeanPolicy, Plan, PlanInput, SourceTree};
use crate::{Json, Refusal, Stop};
use semio_plugin_describe_emitter::contract::{pin_arguments, Mode, Pin, MANIFEST as EMITTER_MANIFEST};
use semio_plugin_describe_emitter::path::relative;
use semio_plugin_describe_stage::{describe_arguments, DescribeMode, Facet};

/// 📸️ Where the sources of a closure run come from: a fresh capture of the live tree or an existing snapshot root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotSources { Capture, Root(String) }

impl SnapshotSources {
    pub fn json(&self) -> Json { match self { SnapshotSources::Capture => Json::Bool(true), SnapshotSources::Root(path) => Json::str(path) } }
}

/// 🔒️ The workspaces a snapshot lock reconciliation is limited to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockScope { Unscoped, Scoped(Vec<String>) }

impl LockScope {
    pub fn json(&self) -> Json {
        match self { LockScope::Unscoped => Json::obj().with("kind", Json::str("unscoped")), LockScope::Scoped(rows) => Json::obj().with("kind", Json::str("scoped")).with("manifests", Json::arr(rows.iter().map(Json::str))) }
    }
}

/// 🔒️ Limits snapshot lock reconciliation to the workspaces in the live and captured component plans; `staged` is none when the captured source names no plan.
pub fn component_snapshot_lock_scope(repo_root: &str, no_plugin_ids: bool, live: &Json, staged: Option<&Json>, extra: &[String]) -> LockScope {
    if no_plugin_ids { return LockScope::Scoped(extra.to_vec()); }
    let Some(staged) = staged else { return LockScope::Unscoped };
    let plans = [live, staged];
    let passes = |plan: &Json| plan.get("passes").map(Json::as_array).unwrap_or(&[]).to_vec();
    if plans.iter().any(|plan| passes(plan).is_empty() || !independent(plan)) { return LockScope::Unscoped; }
    let mut manifests: Vec<String> = plans.iter().flat_map(|plan| passes(plan)).filter_map(|pass| pass.get("manifest").and_then(Json::as_str).map(|path| relative(repo_root, path))).collect();
    manifests.push(EMITTER_MANIFEST.to_owned());
    manifests.extend(extra.iter().cloned());
    LockScope::Scoped(manifests)
}

/// ✍️ The planned `components describe`: the admitted selection, its Cargo pass plan and the build options the driver run takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribePlan { pub facet: Facet, pub profile: Mode, pub selected: Option<Vec<String>>, pub plan: Plan, pub emitter_pin: Option<Pin>, pub minimum_lane_free_bytes: Option<u64>, pub snapshot_lock_scoped: bool, pub snapshot_sources: Option<SnapshotSources> }

/// ✍️ Plans `components describe` over one source tree. `same_checkout` says the invocation runs in its own Original workspace; `platform` is the host.
pub fn components_describe_plan(tree: &dyn SourceTree, policy: &LeanPolicy, repo_root: &str, mode: Mode, same_checkout: bool, platform: &str, segments: &[String], cancelled: &dyn Fn() -> bool) -> Result<DescribePlan, Stop> {
    let arguments = describe_arguments(segments, Some(mode.as_str()), platform).map_err(|text| Refusal { wire: text.en.clone(), text })?;
    if !same_checkout || arguments.profile != mode { return Err(Refusal::plain("Describe selection must match its actual Original workspace and mode", "Die Describe-Auswahl muss zu ihrem tatsächlichen Original-Arbeitsbereich und Modus passen").into()); }
    let emitter_pin = arguments.published_emitter.as_deref().map(|value| pin_arguments(value, mode.as_str(), platform)).transpose().map_err(|text| Refusal { wire: text.en.clone(), text })?;
    let selected = (!arguments.all).then(|| arguments.plugin_ids.clone());
    let workspaces = discover(tree, repo_root, None, cancelled)?;
    let plan = component_pass_plan(&PlanInput { root: repo_root, plugin_ids: selected.as_deref(), mode, workspaces: &workspaces, groups: None, inventory_complete: true }, policy)?;
    let snapshot_sources = if arguments.snapshot_sources { Some(SnapshotSources::Capture) } else { arguments.snapshot_root.clone().map(SnapshotSources::Root) };
    Ok(DescribePlan { facet: arguments.facet, profile: arguments.profile, snapshot_lock_scoped: arguments.snapshot_sources && selected.is_some(), selected, plan, emitter_pin, minimum_lane_free_bytes: arguments.minimum_lane_free_bytes, snapshot_sources })
}

/// 🧾️ The one line a finished `components describe` prints.
pub fn components_describe_summary(described: usize, profile: &str, report: &str) -> String { format!("components describe: {described} component(s) described from {profile} bytes; report {report}") }

/// 🧾️ The one line a finished `components iterate` prints.
pub fn iterated_component_summary(plugin_id: &str, report: &str) -> String { format!("Iterated {plugin_id}; report {report}") }

/// 🔁️ Admits `components iterate` only from its actual prototype Original.
pub fn require_iterate_component_original(same_checkout: bool, build_mode: &str) -> Result<(), Refusal> {
    if !same_checkout || build_mode != "prototype" { return Err(Refusal::plain("Iterated component requires its actual prototype Original", "Die iterierte Komponente erfordert ihr tatsächliches Prototyp-Original")); }
    Ok(())
}

/// 🎯️ What a closure run claims before anything is prepared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureStart {
    pub repo_root: String, pub authority_source_root: String, pub mode: String, pub facet: String,
    pub retained_claim: bool, pub retained_emitter: bool, pub emitter_held: bool, pub emitter_pin: bool,
    pub cut_source_root: Option<String>, pub snapshot_sources: Option<SnapshotSources>,
}

/// 🎯️ The admitted source of a closure run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureSource { pub requested: Option<String>, pub source_root: String, pub prepare_live: bool, pub capture: bool, pub hold: bool }

impl ClosureSource {
    pub fn json(&self) -> Json {
        Json::obj().with_some("requested", self.requested.as_ref().map(Json::str)).with("sourceRoot", Json::str(&self.source_root)).with("prepareLive", Json::Bool(self.prepare_live)).with("capture", Json::Bool(self.capture)).with("hold", Json::Bool(self.hold))
    }
}

/// 🎯️ Admits the source a component closure run builds from before anything is prepared: the held cut, a retained managed snapshot, a fresh capture or the live tree. `admit_retained_emitter` runs once the claim is admitted; `managed` says whether a path is a managed checkout directory.
pub fn component_closure_start(input: &ClosureStart, admit_retained_emitter: Option<&dyn Fn() -> Result<(), Refusal>>, managed: &dyn Fn(&str) -> bool) -> Result<ClosureSource, Refusal> {
    require_retained_component_build(&RetainedBuild { retained: input.retained_claim, emitter: input.retained_emitter, mode: input.mode.clone(), facet: input.facet.clone(), emitter_held: input.emitter_held, emitter_pin: input.emitter_pin })?;
    let (cut, source) = (input.cut_source_root.as_ref(), input.snapshot_sources.as_ref());
    if input.retained_claim && source.is_some() && !matches!((source, cut), (Some(SnapshotSources::Root(path)), Some(cut)) if path == cut) { return Err(Refusal::plain("Exact retained component snapshot required", "Genauer gehaltener Komponenten-Snapshot erforderlich")); }
    if let Some(admit) = admit_retained_emitter { admit()?; }
    let requested = match source { Some(SnapshotSources::Root(path)) => Some(path.clone()), _ => None };
    if input.authority_source_root != input.repo_root && requested.as_ref().is_some_and(|path| *path != input.authority_source_root) { return Err(Refusal::plain("Component snapshot must match the Original source root", "Der Komponenten-Snapshot muss zum Quellwurzelverzeichnis des Originals passen")); }
    if requested.as_deref().is_some_and(|path| !managed(path)) { return Err(Refusal::plain("Retained component snapshot must be a managed checkout directory", "Der gehaltene Komponenten-Snapshot muss ein verwaltetes Checkout-Verzeichnis sein")); }
    let source_root = cut.cloned().or_else(|| requested.clone()).unwrap_or_else(|| input.authority_source_root.clone());
    let prepare_live = cut.is_none() && source_root == input.repo_root;
    Ok(ClosureSource { capture: prepare_live && matches!(source, Some(SnapshotSources::Capture)), hold: requested.is_some() && cut.is_none(), requested, source_root, prepare_live })
}

/// 🗺️ Where the component plan of a closure run comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanSource { Authority, Snapshot, Live }

impl PlanSource {
    pub fn as_str(self) -> &'static str { match self { PlanSource::Authority => "authority", PlanSource::Snapshot => "snapshot", PlanSource::Live => "live" } }
}

/// 🗺️ Names where the component plan of a closure run comes from: the held authority, the captured source image or the live tree.
pub fn component_closure_plan_source(repo_root: &str, source_root: &str, authority: bool) -> PlanSource {
    if authority { PlanSource::Authority } else if source_root != repo_root { PlanSource::Snapshot } else { PlanSource::Live }
}

/// 🏃️ The driver run of a component closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureRun { pub source_targets: bool, pub snapshot_sources: Option<SnapshotSources>, pub describe_mode: DescribeMode }

impl ClosureRun {
    pub fn json(&self) -> Json {
        Json::obj().with("sourceTargets", Json::Bool(self.source_targets)).with_some("snapshotSources", self.snapshot_sources.as_ref().map(SnapshotSources::json)).with("describeMode", Json::str(if self.describe_mode == DescribeMode::Verify { "verify" } else { "local" }))
    }
}

/// 🏃️ Fixes the driver run of a component closure once its source root is known (after any capture) and its plan is planned.
pub fn component_closure_run(repo_root: &str, authority_source_root: &str, mode: &str, source_root: &str, snapshot_sources: Option<&SnapshotSources>, retained_claim: bool, plan: &Json) -> Result<ClosureRun, Refusal> {
    if retained_claim && !independent(plan) { return Err(Refusal::plain("Independent retained component plan required", "Unabhängiger gehaltener Komponentenplan erforderlich")); }
    let moved = source_root != repo_root;
    Ok(ClosureRun { source_targets: moved, snapshot_sources: if moved && source_root != authority_source_root { Some(SnapshotSources::Root(source_root.to_owned())) } else { snapshot_sources.cloned() }, describe_mode: if mode == "release" { DescribeMode::Verify } else { DescribeMode::Local } })
}
