//! 🧪️ Selects explicitly declared Vitest files in project lookup order.
use super::{metadata, runner, Serialize, Value, Workspace, POLICY};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Owner {
    #[serde(rename = "vitestRoot")]
    pub(super) project: String,
    #[serde(rename = "vitestConfig")]
    pub(super) config: String,
    #[serde(skip)]
    pub(super) environment: &'static str,
}

pub(super) enum Resolution { Owned(Owner), Unowned, Dynamic }

fn join(project: &str, relative: &str) -> Option<String> {
    if relative.is_empty() || relative.starts_with('/') || relative.contains(['\\', '\0']) { return None; }
    let mut parts = Vec::new();
    for piece in project.split('/').chain(relative.split('/')) {
        match piece { "" | "." => {}, ".." => { parts.pop()?; }, _ => parts.push(piece) }
    }
    Some(if parts.is_empty() { ".".to_owned() } else { parts.join("/") })
}

struct Config {
    path: String,
    exact: Option<(BTreeSet<String>, &'static str)>,
}

#[derive(Default)]
pub(super) struct Projects {
    configs: BTreeMap<String, Vec<Config>>,
    verified: BTreeSet<String>,
}

impl Projects {
    fn read(project: &str, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Option<Vec<Config>> {
        let policy = &POLICY["vitest"];
        let manifest = join(project, policy["projectFile"].as_str()?)?;
        let text = match metadata(workspace, &manifest, cancelled) {
            Some(Some(text)) => text,
            Some(None) => return Some(Vec::new()),
            None => {
                for directory in runner::ancestors(&manifest).take_while(|path| *path != ".") {
                    if cancelled() { return None; }
                    if matches!(workspace.observe_optional_bytes(directory, 0, cancelled, &mut |_| {}), Ok(false)) {
                        return Some(Vec::new());
                    }
                }
                return None;
            }
        };
        let document: Value = serde_json::from_str(&text).ok()?;
        Self::declarations(project, &document["metadata"]["semio"][policy["declaration"].as_str()?], cancelled)
    }

    fn declarations(project: &str, entries: &Value, cancelled: &dyn Fn() -> bool) -> Option<Vec<Config>> {
        let mut configs = Vec::new();
        let mut seen = BTreeSet::new();
        for entry in entries.as_array().into_iter().flatten() {
            let path = entry.as_str().or_else(|| entry["config"].as_str())?.strip_prefix("{projectRoot}/")?;
            if !seen.insert(path) { return None; }
            let exact = if entry.is_string() { None } else {
                let environment = match entry["environment"].as_str()? {
                    "node" => "node", "jsdom" | "happy-dom" => "dom", _ => return None,
                };
                let members = entry["files"].as_array()?;
                if members.is_empty() { return None; }
                let mut files = BTreeSet::new();
                for member in members {
                    if cancelled() { return None; }
                    let file = member.as_str()?;
                    if file.contains(['*','?','{','}','[',']']) { return None; }
                    files.insert(join(project, file)?);
                }
                Some((files, environment))
            };
            configs.push(Config { path: path.to_owned(), exact });
        }
        Some(configs)
    }

    pub(super) fn owner(&mut self, file: &str, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Option<Resolution> {
        let rules = &POLICY["vitest"];
        let mut names = Vec::new();
        for parent in runner::ancestors(file) {
            for location in rules["projectLocations"].as_array()? { names.push(join(parent, location.as_str()?)?); }
        }
        for project in rules["foreignProjects"].as_array()? { names.push(project.as_str()?.to_owned()); }
        for project in &names {
            if cancelled() { return None; }
            if !self.configs.contains_key(project) {
                self.configs.insert(project.clone(), Self::read(project, workspace, cancelled)?);
            }
        }
        for project in names {
            for config in self.configs.get(&project)? {
                let Some((files, environment)) = config.exact.as_ref() else { return Some(Resolution::Dynamic); };
                let path = join(&project, &config.path)?;
                if !self.verified.contains(&path) {
                    metadata(workspace, &path, cancelled)??;
                    self.verified.insert(path);
                }
                if files.contains(file) {
                    return Some(Resolution::Owned(Owner { project, config: config.path.clone(), environment }));
                }
            }
        }
        Some(Resolution::Unowned)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_members_resolve_relative_to_the_declaring_project() {
        let data: Value = serde_json::from_str(include_str!("../🎯️affected/🧪️tests/exact-config.json")).unwrap();
        let configs = serde_json::json!([data["declaration"]]);
        let project = data["project"].as_str().unwrap();
        let entries = Projects::declarations(project, &configs, &|| false).unwrap();
        let (files, environment) = entries[0].exact.as_ref().unwrap();
        assert_eq!(entries[0].path, data["owner"]["config"].as_str().unwrap());
        assert_eq!(*environment, data["owner"]["environment"].as_str().unwrap());
        assert_eq!(files, &BTreeSet::from([data["file"].as_str().unwrap().to_owned()]));
        assert!(Projects::declarations(project, &configs, &|| true).is_none());
    }
}
