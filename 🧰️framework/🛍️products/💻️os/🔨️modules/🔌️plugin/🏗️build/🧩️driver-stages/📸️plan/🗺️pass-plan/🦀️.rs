//! 🗺️ The component pass plan: the plugin and extension components of a source tree grouped by the Cargo workspace that owns them, and the Cargo passes that build them (one pass per workspace, lean or thin link profile and primary group), admitted against the native build schema.
//! @see ../../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json (`componentLinks`)
//! @see 🧬️schema/🔣️collation.json (the recorded `localeCompare` order of the repository paths)

#[path = "✅️admission/🦀️.rs"]
pub mod admission;

use crate::{Json, Refusal, Stop};
use semio_plugin_describe_emitter::contract::Mode;
use semio_plugin_describe_emitter::path::{is_absolute, js_order, resolve};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

const COLLATION: &str = include_str!("🧬️schema/🔣️collation.json");
const PROFILE_SCHEMA: &str = include_str!("../../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json");

/// 📜️ The repository file that lists the generated directories discovery skips.
pub const POLICY_FILE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";

//#region 🔤️ Collation

struct Collation { weights: HashMap<char, (u32, u32)>, ignorable: HashSet<char> }

fn collation() -> &'static Collation {
    static CELL: OnceLock<Collation> = OnceLock::new();
    CELL.get_or_init(|| {
        let table = Json::parse(COLLATION).expect("collation table");
        let mut weights = HashMap::new();
        for (primary, group) in table.get("groups").map(Json::as_array).unwrap_or(&[]).iter().enumerate() {
            for (tertiary, text) in group.as_array().iter().enumerate() { if let Some(character) = text.as_str().and_then(|text| text.chars().next()) { weights.insert(character, (primary as u32, tertiary as u32)); } }
        }
        let ignorable = table.get("ignorable").map(Json::as_array).unwrap_or(&[]).iter().filter_map(Json::as_str).filter_map(|text| text.chars().next()).collect();
        Collation { weights, ignorable }
    })
}

/// 🔤️ Orders two strings the way `String.prototype.localeCompare` of the recorded ICU does for repository paths: by the primary weights of their characters first, then by their tertiary weights (lowercase before uppercase); ignorable characters carry no weight and a character the table never recorded sorts after every recorded one by code point.
pub fn locale_compare(left: &str, right: &str) -> Ordering {
    let table = collation();
    let weigh = |text: &str| -> Vec<(u32, u32)> { text.chars().filter(|character| !table.ignorable.contains(character)).map(|character| table.weights.get(&character).copied().unwrap_or((u32::MAX / 2 + character as u32, 0))).collect() };
    let (left, right) = (weigh(left), weigh(right));
    left.iter().map(|weight| weight.0).cmp(right.iter().map(|weight| weight.0)).then_with(|| left.iter().map(|weight| weight.1).cmp(right.iter().map(|weight| weight.1)))
}

//#endregion

//#region 🪶 Lean policy

/// 🪶 The authored link profile of one build mode: its default and the components that flip it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links { pub lean_default: bool, pub listed: Vec<String> }

/// 🪶 The link profile of the components of both build modes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeanPolicy { pub release: Links, pub prototype: Links }

impl LeanPolicy {
    pub fn from_json(links: &Json) -> Self {
        let read = |mode: &str| {
            let row = links.get(mode);
            let names = |key: &str| row.and_then(|row| row.get(key)).map(|list| list.as_array().iter().filter_map(|item| item.as_str().or_else(|| item.get("package").and_then(Json::as_str))).map(str::to_owned).collect::<Vec<_>>());
            Links { lean_default: row.and_then(|row| row.get("default")).and_then(Json::as_str) == Some("lean"), listed: names("thin").or_else(|| names("lean")).unwrap_or_default() }
        };
        Self { release: read("release"), prototype: read("prototype") }
    }

    /// 🪶 The policy the profile schema ships.
    pub fn shipped() -> &'static LeanPolicy {
        static CELL: OnceLock<LeanPolicy> = OnceLock::new();
        CELL.get_or_init(|| {
            let schema = Json::parse(PROFILE_SCHEMA).expect("profile schema");
            LeanPolicy::from_json(schema.get("definitions").and_then(|rows| rows.get("PolicyProtocol")).and_then(|row| row.get("const")).and_then(|row| row.get("componentLinks")).expect("componentLinks"))
        })
    }

    /// 🪶 Whether a component links lean: the authored default of its mode, flipped only by a listed exception.
    pub fn uses_lean(&self, mode: Mode, name: &str) -> bool {
        let links = if mode == Mode::Release { &self.release } else { &self.prototype };
        let listed = links.listed.iter().any(|row| row == name);
        if links.lean_default { !listed } else { listed }
    }
}

//#endregion

//#region 🌳️ Source tree and discovery

/// 🌳️ The files of one source tree, read through a port so a plan is the same on disk, in a snapshot and in memory.
pub trait SourceTree {
    fn entries(&self, directory: &str) -> Vec<(String, bool)>;
    fn read(&self, path: &str) -> Option<String>;
}

/// 💾️ The source tree of a directory on disk.
pub struct DiskTree;

impl SourceTree for DiskTree {
    fn entries(&self, directory: &str) -> Vec<(String, bool)> {
        let Ok(rows) = std::fs::read_dir(directory) else { return Vec::new() };
        rows.filter_map(Result::ok).filter_map(|row| Some((row.file_name().to_str()?.to_owned(), row.file_type().ok()?.is_dir()))).collect()
    }
    fn read(&self, path: &str) -> Option<String> { std::fs::read_to_string(path).ok() }
}

/// 🧠️ A source tree held in memory under one absolute root.
pub struct MemoryTree { files: BTreeMap<String, String> }

impl MemoryTree {
    pub fn new(root: &str, files: impl IntoIterator<Item = (String, String)>) -> Self {
        Self { files: files.into_iter().map(|(path, text)| (resolve(&format!("{root}/{path}")), text)).collect() }
    }
}

impl SourceTree for MemoryTree {
    fn entries(&self, directory: &str) -> Vec<(String, bool)> {
        let prefix = format!("{}/", directory.trim_end_matches('/'));
        let mut rows: BTreeMap<String, bool> = BTreeMap::new();
        for path in self.files.keys().filter_map(|path| path.strip_prefix(&prefix)) {
            match path.split_once('/') { Some((name, _)) => { rows.insert(name.to_owned(), true); } None => { rows.insert(path.to_owned(), false); } }
        }
        rows.into_iter().collect()
    }
    fn read(&self, path: &str) -> Option<String> { self.files.get(path).cloned() }
}

/// 🧱️ One Cargo workspace and the plugin and extension component packages it owns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace { pub manifest: String, pub packages: Vec<String>, pub manifests: BTreeMap<String, String>, pub plugin_ids: BTreeMap<String, String> }

impl Workspace {
    pub fn json(&self) -> Json {
        let map = |rows: &BTreeMap<String, String>| Json::Obj(rows.iter().map(|(key, value)| (key.clone(), Json::str(value))).collect());
        Json::obj().with("manifest", Json::str(&self.manifest)).with("packages", Json::arr(self.packages.iter().map(Json::str))).with("manifests", map(&self.manifests)).with("pluginIds", map(&self.plugin_ids))
    }
}

fn dirname(path: &str) -> String { resolve(&format!("{path}/..")) }

fn parse_manifest(tree: &dyn SourceTree, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<semio_framework_toml_syntax::Value>, Stop> {
    let Some(text) = tree.read(path) else { return Ok(None) };
    match semio_framework_toml_syntax::parse(&text, cancelled) {
        Ok(value) => Ok(Some(value)),
        Err(_) if cancelled() => Err(Stop::Cancelled),
        Err(error) => Err(Stop::Refused(Refusal::plain(format!("Cargo manifest {path} is not valid TOML: {error}"), format!("Das Cargo-Manifest {path} ist kein gültiges TOML: {error}")))),
    }
}

/// 🔎️ Every plugin and extension component of the tree, grouped by the workspace that owns it (`package.workspace` or the nearest `[workspace]` ancestor), the largest workspace first. `only` restricts the result to those workspace directories, in its order.
pub fn discover(tree: &dyn SourceTree, root: &str, only: Option<&[String]>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Workspace>, Stop> {
    let policy = tree.read(&resolve(&format!("{root}/{POLICY_FILE}"))).and_then(|text| Json::parse(&text)).ok_or_else(|| Refusal::plain("Cache policy of the repository is unreadable", "Die Cache-Richtlinie des Repositorys ist nicht lesbar"))?;
    let mut skipped: HashSet<String> = policy.get("generatedDirectories").map(Json::as_array).unwrap_or(&[]).iter().filter_map(Json::as_str).map(str::to_owned).collect();
    skipped.extend([".🧬semio".to_owned(), "temp".to_owned()]);
    let mut owners: Vec<(String, BTreeMap<String, String>)> = Vec::new();
    let mut plugin_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut pending = vec![resolve(root)];
    while let Some(directory) = pending.pop() {
        if cancelled() { return Err(Stop::Cancelled); }
        for (name, is_directory) in tree.entries(&directory) {
            let path = format!("{directory}/{name}");
            if is_directory { if !skipped.contains(&name) { pending.push(path); } continue; }
            if name != "Cargo.toml" { continue; }
            let Some(parsed) = parse_manifest(tree, &path, cancelled)? else { continue };
            let package = parsed.get("package");
            let component = package.get("metadata").get("component").get("package");
            let kind = package.get("metadata").get("semio").get("component-kind").text();
            let (Some(identity), true, Some(package_name)) = (component.text().filter(|text| !text.is_empty()), matches!(kind, Some("plugin" | "extension")), package.get("name").text()) else { continue };
            let workspace = workspace_of(tree, &path, package.get("workspace").text(), cancelled)?;
            match owners.iter_mut().find(|(manifest, _)| *manifest == workspace) { Some((_, rows)) => { rows.insert(package_name.to_owned(), path.clone()); } None => owners.push((workspace, BTreeMap::from([(package_name.to_owned(), path.clone())]))) }
            plugin_ids.insert(package_name.to_owned(), identity.strip_prefix("semio:").unwrap_or(identity).to_owned());
        }
    }
    let selected: Option<Vec<String>> = only.map(|rows| rows.iter().map(|row| resolve(&format!("{root}/{row}/Cargo.toml"))).collect());
    let mut kept: Vec<(String, BTreeMap<String, String>)> = owners.into_iter().filter(|(manifest, _)| selected.as_ref().map_or(true, |rows| rows.contains(manifest))).collect();
    let rank = |manifest: &str| selected.as_ref().and_then(|rows| rows.iter().position(|row| row == manifest)).unwrap_or(0);
    kept.sort_by(|(left, left_rows), (right, right_rows)| rank(left).cmp(&rank(right)).then(right_rows.len().cmp(&left_rows.len())).then_with(|| locale_compare(left, right)));
    Ok(kept.into_iter().map(|(manifest, rows)| {
        let mut packages: Vec<String> = rows.keys().cloned().collect();
        packages.sort_by(|left, right| js_order(left, right));
        let ids = packages.iter().map(|name| (name.clone(), plugin_ids[name].clone())).collect();
        Workspace { manifest, packages, manifests: rows, plugin_ids: ids }
    }).collect())
}

fn workspace_of(tree: &dyn SourceTree, manifest: &str, declared: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<String, Stop> {
    if let Some(declared) = declared { return Ok(resolve(&if is_absolute(declared) { format!("{declared}/Cargo.toml") } else { format!("{}/{declared}/Cargo.toml", dirname(manifest)) })); }
    let mut directory = dirname(manifest);
    loop {
        let candidate = resolve(&format!("{directory}/Cargo.toml"));
        if parse_manifest(tree, &candidate, cancelled)?.is_some_and(|value| !value.get("workspace").absent()) { return Ok(candidate); }
        let parent = dirname(&directory);
        if parent == directory { return Ok(manifest.to_owned()); }
        directory = parent;
    }
}

//#endregion

//#region 🗺️ Plan

/// 📦️ One package of a pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package { pub name: String, pub manifest: String }

/// 🛤️ One Cargo pass over one workspace manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass { pub id: String, pub manifest: String, pub packages: Vec<Package>, pub target: String, pub profile: String }

impl Pass {
    pub fn json(&self) -> Json {
        Json::obj().with("id", Json::str(&self.id)).with("manifest", Json::str(&self.manifest))
            .with("packages", Json::arr(self.packages.iter().map(|row| Json::obj().with("name", Json::str(&row.name)).with("manifest", Json::str(&row.manifest)))))
            .with("target", Json::str(&self.target)).with("profile", Json::str(&self.profile))
    }
}

/// 🗺️ An admitted native build plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan { pub passes: Vec<Pass> }

impl Plan {
    pub fn json(&self) -> Json { Json::obj().with("version", Json::Int(1)).with("passes", Json::arr(self.passes.iter().map(Pass::json))) }
}

/// 🏷️ One primary group: the members of a workspace, mode and link profile that are built as one pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimaryGroup { pub workspace: String, pub mode: Mode, pub lean: bool, pub members: Vec<String> }

fn read_groups(groups: Option<&Json>) -> Result<Vec<PrimaryGroup>, Refusal> {
    Ok(admission::admit_primary_groups(groups)?.iter().filter_map(|row| Some(PrimaryGroup {
        workspace: row.get("workspace")?.as_str()?.to_owned(), mode: Mode::parse(row.get("mode")?.as_str()?)?, lean: row.get("lean")?.as_bool()?,
        members: row.get("members")?.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect(),
    })).collect())
}

/// 🗺️ The inputs of one plan: the tree root, the selected plugin ids (every component when absent, in insertion order), the build mode, the discovered workspaces, the declared primary groups and whether the workspaces are the authoritative inventory.
pub struct PlanInput<'a> { pub root: &'a str, pub plugin_ids: Option<&'a [String]>, pub mode: Mode, pub workspaces: &'a [Workspace], pub groups: Option<&'a Json>, pub inventory_complete: bool }

fn under(root: &str, workspace: &str) -> String { resolve(&if is_absolute(workspace) { workspace.to_owned() } else { format!("{root}/{workspace}") }) }

/// 🗺️ The release driver's plan: one pass per component workspace, link profile and primary group, each staging into its profile's deliverable directory. An unknown plugin id and a primary group that names no member of its discovered workspace are refused.
pub fn component_pass_plan(input: &PlanInput<'_>, policy: &LeanPolicy) -> Result<Plan, Refusal> {
    let known: BTreeSet<&str> = input.workspaces.iter().flat_map(|row| row.plugin_ids.values().map(String::as_str)).collect();
    let unknown: Vec<&str> = input.plugin_ids.unwrap_or(&[]).iter().map(String::as_str).filter(|id| !known.contains(id)).collect();
    if !unknown.is_empty() { let names = unknown.join(", "); return Err(Refusal::plain(format!("Release plan names no discovered component: {names}"), format!("Der Release-Plan nennt keine erkannte Komponente: {names}"))); }
    let assignments = read_groups(input.groups)?;
    let mut seen: BTreeSet<(String, &'static str, String)> = BTreeSet::new();
    for entry in &assignments {
        let manifest = under(input.root, &entry.workspace);
        let workspace = input.workspaces.iter().find(|row| row.manifest == manifest);
        if workspace.is_none() && input.inventory_complete {
            return Err(Refusal::catalog("failed", "caching.cargo.primary-group-requires-a-discovered-workspace", &Json::obj().with("workspace", Json::str(&entry.workspace)), format!("Primary group requires a discovered workspace: {}", entry.workspace), format!("Primärgruppe erfordert einen erkannten Arbeitsbereich: {}", entry.workspace)));
        }
        for name in &entry.members {
            let duplicate = !seen.insert((manifest.clone(), entry.mode.as_str(), name.clone()));
            if duplicate || workspace.is_some_and(|row| !row.packages.contains(name) || policy.uses_lean(entry.mode, name) != entry.lean) {
                return Err(Refusal::catalog("invalid", "caching.cargo.invalid-or-duplicate-primary-group-member", &Json::obj().with("name", Json::str(name)), format!("Invalid or duplicate primary group member: {name}"), format!("Ungültiges oder doppeltes Mitglied der Primärgruppe: {name}")));
            }
        }
    }
    let profile = input.mode.as_str();
    let target = &semio_plugin_describe_stage::schemas().target;
    let mut passes = Vec::new();
    for (index, workspace) in input.workspaces.iter().enumerate() {
        let packages: Vec<&String> = workspace.packages.iter().filter(|name| input.plugin_ids.map_or(true, |ids| ids.contains(&workspace.plugin_ids[*name]))).collect();
        let id = format!("{profile}-{index:02}");
        for lean in [true, false] {
            let group: Vec<&String> = packages.iter().copied().filter(|name| policy.uses_lean(input.mode, name) == lean).collect();
            if group.is_empty() { continue; }
            let selected: Vec<&PrimaryGroup> = assignments.iter().filter(|row| row.mode == input.mode && row.lean == lean && under(input.root, &row.workspace) == workspace.manifest).collect();
            let assigned: BTreeSet<&String> = selected.iter().flat_map(|row| row.members.iter()).collect();
            let mut parts: Vec<Vec<&String>> = selected.iter().map(|row| group.iter().copied().filter(|name| row.members.contains(*name)).collect()).collect();
            parts.push(group.iter().copied().filter(|name| !assigned.contains(name)).collect());
            for (part_index, part) in parts.iter().enumerate().filter(|(_, part)| !part.is_empty()) {
                let suffix = if selected.is_empty() { String::new() } else { format!("-g{part_index}") };
                passes.push(Pass { id: format!("{}{suffix}", if lean { format!("{id}-lean") } else { id.clone() }), manifest: workspace.manifest.clone(), packages: part.iter().map(|name| Package { name: (*name).clone(), manifest: workspace.manifests[*name].clone() }).collect(), target: target.clone(), profile: profile.to_owned() });
            }
        }
    }
    let plan = Plan { passes };
    admission::admit_plan(&plan.json())?;
    Ok(plan)
}

//#endregion
