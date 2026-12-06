//! 🏗️ Technology detection of the codebase: the technology and bundle detection that gives every path its owning bundle. See [`super`].

use super::*;
use std::sync::Arc;

const TECHNOLOGY_GROUPS: &[&str] = &["🔨️modules", "🛍️products", "🔌️plugins"];
const BUNDLE_GROUPS: &[&str] = &["🔨️modules", "🗿️artifacts", "sites"];

struct IndexedBundle {
    technology: usize,
    bundle: usize,
    id: String,
}

pub(super) struct TechnologyInventory {
    technologies: Vec<Technology>,
    by_name: HashMap<String, usize>,
    by_root: HashMap<String, IndexedBundle>,
}

impl TechnologyInventory {
    fn new(technologies: Vec<Technology>) -> Self {
        let mut inventory = Self { technologies, by_name: HashMap::new(), by_root: HashMap::new() };
        for (ti, technology) in inventory.technologies.iter().enumerate() {
            inventory.by_name.entry(technology.name.clone()).or_insert(ti);
        }
        for (ti, technology) in inventory.technologies.iter().enumerate() {
            for (bi, bundle) in technology.bundles.iter().flatten().enumerate() {
                let root = normalize_path(&bundle.root);
                if !root.is_empty() {
                    let id = inventory.bundle_id(bundle);
                    inventory.by_root.entry(root).or_insert(IndexedBundle { technology: ti, bundle: bi, id });
                }
            }
        }
        inventory
    }

    fn lookup(&self, path: &str) -> Option<(&String, &IndexedBundle)> {
        let normalized = artifact_ids::id_path(path);
        let mut ancestor = normalized.as_ref();
        loop {
            if let Some(owner) = self.by_root.get_key_value(ancestor) { return Some(owner); }
            ancestor = ancestor.rsplit_once('/')?.0;
        }
    }

    fn owner(&self, path: &str) -> Option<&Bundle> {
        let (_, owner) = self.lookup(path)?;
        self.technologies[owner.technology].bundles.as_ref()?.get(owner.bundle)
    }

    pub(super) fn owner_identity(&self, path: &str) -> Option<(&str, &str)> {
        self.lookup(path).map(|(root, owner)| (root.as_str(), owner.id.as_str()))
    }

    fn bundle_id(&self, bundle: &Bundle) -> String {
        let (technology, code) = split_bundle_name(&bundle.name);
        let emoji = self.by_name.get(technology)
            .map_or_else(|| emoji_text(derive_technology_kind(technology).as_str()), |&index| technology_kind_emoji(&self.technologies[index]));
        format!("{emoji}{}{}{}", flat(technology), bundle_kind_emoji(bundle), flat(code))
    }
}

fn visible(name: &str) -> bool {
    !name.starts_with('.') && !matches!(name, "node_modules" | "target" | "temp")
}

//#region 🗂️Codebase
//#region 🏗️Technologies
impl Codebase {
    /// 📁️ Reports whether a root-level directory is a technology directory.
    fn is_technology_dir(&self, name: &str) -> bool {
        let Some(content) = self.read_text(&format!("{name}/README.md")) else { return false };
        if !content.starts_with("---") {
            return false;
        }
        if name.starts_with('.') {
            return false;
        }
        !matches!(name, "node_modules" | "target" | "temp")
    }

    /// 🧾️ Decodes the leading `---` front matter block of a document.
    fn front_matter(&self, relative: &str) -> Option<serde_json::Value> {
        let content = self.read_text(relative)?;
        if !content.starts_with("---") {
            return None;
        }
        let end = content[3..].find("---")?;
        if end == 0 {
            return None;
        }
        semio_framework_repo_yaml::unmarshal(&content[3..3 + end]).ok()
    }

    /// 🧬️ Infers a bundle kind from a bundle's own `package.json` or `project.json`.
    pub fn derive_bundle_kind(&self, root: &str) -> BundleKind {
        for config in ["package.json", "project.json", "📋️project.json"] {
            let Some(content) = self.read_text(&format!("{root}/{config}")) else { continue };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else { continue };
            let Some(raw) = value.get("bundleKind").and_then(serde_json::Value::as_str) else { continue };
            if let Ok(kind) = serde_json::from_value::<BundleKind>(serde_json::Value::String(raw.to_lowercase())) {
                return kind;
            }
        }
        BundleKind::Library
    }

    /// 📦️ Reads a bundle's declared packages from its `package.json`.
    fn load_packages(&self, root: &str) -> Vec<Package> {
        let Some(content) = self.read_text(&format!("{root}/package.json")) else { return Vec::new() };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else { return Vec::new() };
        let name = value.get("name").and_then(serde_json::Value::as_str).unwrap_or_default();
        if name.is_empty() {
            return Vec::new();
        }
        vec![Package {
            name: name.to_string(),
            version: value.get("version").and_then(serde_json::Value::as_str).unwrap_or_default().to_string(),
            path: root.to_string(),
            kind: "npm".to_string(),
        }]
    }

    /// 🧱️ Reads the `sourceRoot` and `tags` a bundle's project or package manifest declares.
    fn apply_manifest(&self, bundle: &mut Bundle) {
        let Some(config) = ["project.json", "📋️project.json", "package.json"].into_iter()
            .map(|name| format!("{}/{}", bundle.root, name)).find(|path| self.exists(path)) else { return };
        let Some(content) = self.read_text(&config) else { return };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else { return };
        bundle.source_root = value.get("sourceRoot").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
        bundle.tags = value
            .get("tags")
            .and_then(serde_json::Value::as_array)
            .map(|items| items.iter().filter_map(serde_json::Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
    }

    /// 🎨️ Reads a bundle's declared emoji from its `AGENTS.md` front matter.
    fn bundle_emoji(&self, root: &str) -> String {
        self.front_matter(&format!("{root}/AGENTS.md"))
            .and_then(|value| value.get("bundle").and_then(|bundle| bundle.get("emoji")).and_then(serde_json::Value::as_str).map(str::to_string))
            .unwrap_or_default()
    }

    /// 🏠️ Walks the repository root and returns every technology with its bundles.
    pub fn technologies(&self) -> Vec<Technology> {
        self.technology_inventory().technologies.clone()
    }

    pub(super) fn technology_inventory(&self) -> Arc<TechnologyInventory> {
        let mut cache = self.technologies.lock().expect("technology cache");
        Arc::clone(cache.get_or_insert_with(|| Arc::new(TechnologyInventory::new(self.load_technologies()))))
    }

    /// 🔃️ Every bundle of every technology, in technology order.
    pub fn bundles(&self) -> Vec<Bundle> {
        self.technology_inventory().technologies.iter().flat_map(|technology| technology.bundles.iter().flatten().cloned()).collect()
    }

    fn physical_dirs(&self, root: &str) -> Vec<String> {
        let mut directories: Vec<_> = std::fs::read_dir(self.root_dir.join(root)).into_iter().flatten().flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| visible(name)).collect();
        directories.sort();
        directories
    }

    fn technology_groups(&self, parent: &str, candidates: &mut Vec<(String, bool)>) {
        for folder in self.physical_dirs(parent).into_iter().filter(|name| TECHNOLOGY_GROUPS.contains(&name.as_str())) {
            let group = format!("{parent}/{folder}");
            candidates.push((group.clone(), true));
            for child in self.physical_dirs(&group) {
                let path = format!("{group}/{child}");
                if self.root_dir.join(&path).to_string_lossy().encode_utf16().count() > 256 { continue; }
                candidates.push((path.clone(), true));
                self.technology_groups(&path, candidates);
            }
        }
    }

    fn bundle_roots(&self, technology: &str, modern: bool) -> Vec<(String, String, bool)> {
        let mut roots = Vec::new();
        for child in self.physical_dirs(technology) {
            let root = format!("{technology}/{child}");
            if child == "sites" || modern && BUNDLE_GROUPS.contains(&child.as_str()) {
                for member in self.physical_dirs(&root) {
                    roots.push((format!("{root}/{member}"), member, child == "sites"));
                }
            } else if !modern || !matches!(child.as_str(), "📦️packages" | "🧪️tests" | "🧫️fixtures" | "🔮️oracles" | "🧬️schema") {
                roots.push((root, child, false));
            }
        }
        roots
    }

    /// 📖️ The uncached technology walk.
    fn load_technologies(&self) -> Vec<Technology> {
        let mut technologies = Vec::new();
        let mut candidates = Vec::new();
        for name in self.physical_dirs("") {
            self.technology_groups(&name, &mut candidates);
            candidates.push((name, false));
        }
        candidates.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let roots: Vec<_> = candidates.into_iter().filter_map(|(name, modern)| {
            let matter = self.front_matter(&format!("{name}/README.md"));
            if modern {
                let marker = matter.as_ref()?;
                if marker["name"].as_str().is_none_or(str::is_empty)
                    || !matches!(marker["kind"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("user" | "infrastructure" | "research"))
                { return None; }
            } else if !self.is_technology_dir(&name) { return None; }
            Some((name, modern, matter))
        }).collect();
        let owners: BTreeSet<_> = roots.iter().map(|(root, _, _)| root.as_str()).collect();
        for (name, modern, matter) in &roots {
            let raw_name = name.strip_prefix('@').unwrap_or(name).to_string();
            let mut technology_name = raw_name.clone();
            let mut technology_kind = derive_technology_kind(&raw_name);
            if let Some(matter) = matter {
                if let Some(declared) = matter.get("name").and_then(serde_json::Value::as_str) {
                    if !declared.is_empty() {
                        technology_name = declared.to_string();
                    }
                }
                if let Some(declared) = matter.get("kind").and_then(serde_json::Value::as_str) {
                    match declared.to_lowercase().as_str() {
                        "user" => technology_kind = TechnologyKind::User,
                        "infrastructure" => technology_kind = TechnologyKind::Infrastructure,
                        "research" => technology_kind = TechnologyKind::Research,
                        _ => {}
                    }
                }
            }
            let emoji = self
                .front_matter(&format!("{name}/AGENTS.md"))
                .and_then(|matter| matter.get("emoji").and_then(serde_json::Value::as_str).map(str::to_string))
                .unwrap_or_default();
            let mut bundles = Vec::new();
            for (root, sub, site) in self.bundle_roots(name, *modern) {
                if owners.contains(root.as_str()) { continue; }
                let code = if *modern { sub.trim_start_matches(|character: char| !character.is_alphanumeric()) } else { &sub };
                let mut bundle = Bundle {
                    name: format!("{technology_name}/{}", if code.is_empty() { &sub } else { code }),
                    root: root.clone(),
                    source_root: String::new(),
                    technology_name: technology_name.clone(),
                    tags: Vec::new(),
                    kind: if site { BundleKind::Site } else { self.derive_bundle_kind(&root) },
                    emoji: self.bundle_emoji(&root),
                    packages: self.load_packages(&root),
                };
                self.apply_manifest(&mut bundle);
                bundles.push(bundle);
            }
            technologies.push(Technology { name: technology_name, root: name.clone(), kind: technology_kind, emoji, bundles: Some(bundles) });
        }
        technologies
    }

    /// 🆔️ The emoji id of a technology.
    pub fn technology_id(&self, technology: &Technology) -> String {
        format!("{}{}", technology_kind_emoji(technology), flat(&technology.name))
    }

    /// 🎁️ The emoji id of a bundle.
    pub fn bundle_id(&self, bundle: &Bundle) -> String {
        self.technology_inventory().bundle_id(bundle)
    }

    /// 📍️ The id of the deepest bundle containing the path.
    pub fn bundle_id_by_path(&self, path: &str) -> Option<String> {
        let inventory = self.technology_inventory();
        inventory.owner_identity(path).map(|(_, id)| id.to_owned())
    }

    /// 📂️ The bundle owning a path — the deepest matching bundle root.
    pub fn bundle_by_path(&self, path: &str) -> Option<Bundle> {
        self.technology_inventory().owner(path).cloned()
    }
}
//#endregion 🏗️Technologies
//#endregion 🗂️Codebase

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
