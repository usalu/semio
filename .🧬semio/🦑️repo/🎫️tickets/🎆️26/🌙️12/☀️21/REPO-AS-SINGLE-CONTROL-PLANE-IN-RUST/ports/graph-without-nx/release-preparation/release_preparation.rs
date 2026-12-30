//! 🚀️ The generator prerequisites of release orchestrators and component passes.
//! Oracle: `withReleasePipelinePreparation`; cases: the release-pass-generators corpus and `release-preparation.json`.

use crate::native::{utf16, Native};
use serde_json::{Map, Value};

/// 🌲️ What the workspace answers about crates.
pub trait Crates {
    fn component_roots(&self) -> Vec<String>;
    fn is_package(&self, root: &str) -> bool;
    fn generators(&self, root: &str) -> Result<Vec<String>, String>;
}

impl Crates for Native<'_> {
    fn component_roots(&self) -> Vec<String> {
        let generated = |root: &str| root.split('/').any(|part| super::CACHING["generatedDirectories"].as_array().into_iter().flatten().any(|held| held == part));
        let mut roots: Vec<String> = self
            .owners
            .keys()
            .filter(|root| !root.starts_with("compose/") && !root.starts_with("temp/compose/") && !root.contains(".🧬semio") && !generated(root))
            .filter(|root| self.cargo(root).is_some_and(|cargo| super::component_targets::is_component(&cargo.document)))
            .map(|root| if root.is_empty() { ".".to_owned() } else { root.clone() })
            .collect();
        roots.sort_by(|left, right| utf16(left, right));
        roots
    }
    fn is_package(&self, root: &str) -> bool {
        self.cargo(if root == "." { "" } else { root }).is_some_and(|cargo| cargo.package)
    }
    fn generators(&self, root: &str) -> Result<Vec<String>, String> {
        let closure = self.dependency_roots(root, false)?;
        Ok(self.preparation(&closure.iter().map(String::as_str).collect())?.iter().filter_map(|contract| contract["target"].as_str().map(str::to_owned)).collect())
    }
}

fn merge(target: &mut Value, extra: impl IntoIterator<Item = String>) {
    let mut all = target["dependsOn"].as_array().cloned().unwrap_or_default();
    all.extend(extra.into_iter().map(Value::from));
    all.sort_by(|left, right| utf16(left.as_str().unwrap_or_default(), right.as_str().unwrap_or_default()));
    all.dedup();
    target["dependsOn"] = Value::Array(all);
}

fn of_roots<'a>(crates: &dyn Crates, roots: impl Iterator<Item = &'a String>) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for root in roots {
        found.extend(crates.generators(root)?);
    }
    Ok(found)
}

/// 🏗️ Adds the prerequisites to every release orchestrator, then to every component pass.
pub fn prepare(project: &str, targets: &mut [(String, Value)], crates: &dyn Crates) -> Result<(), String> {
    let mut components: Option<Vec<String>> = None;
    let declared = |target: &Value, key: &str| Some(target["metadata"]["semio"][key].clone()).filter(|value| !value.is_null());
    for (_, target) in targets.iter_mut() {
        let Some(pipeline) = declared(target, "release") else { continue };
        let (Some(prerequisites), Some(jobs)) = (pipeline["prerequisites"].as_array(), pipeline["jobs"].as_array()) else {
            return Err(format!("Release pipeline must be an uncached orchestrator with prerequisites and jobs: {project}"));
        };
        if target["metadata"]["semio"]["orchestrator"] != true || target["cache"] != false {
            return Err(format!("Release pipeline must be an uncached orchestrator with prerequisites and jobs: {project}"));
        }
        let mut roots = components.get_or_insert_with(|| crates.component_roots()).clone();
        for root in jobs.iter().filter_map(|job| job["root"].as_str()).map(|root| root.replace('\\', "/")).filter(|root| crates.is_package(root)) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        let generators = of_roots(crates, roots.iter())?;
        merge(target, prerequisites.iter().filter_map(Value::as_str).map(str::to_owned).chain(generators));
    }
    for (_, target) in targets.iter_mut() {
        let Some(pass) = declared(target, "componentPassV1") else { continue };
        let Some(manifest) = pass["workspace"].as_str().filter(|path| pass["version"] == 1 && path.ends_with("Cargo.toml")) else {
            return Err(format!("Release component pass must name its Cargo workspace manifest: {project}"));
        };
        let manifest = manifest.replace('\\', "/");
        let directory = manifest.rsplit_once('/').map_or(".", |(directory, _)| directory);
        let below = components.get_or_insert_with(|| crates.component_roots()).iter().filter(|root| directory == "." || *root == directory || root.starts_with(&format!("{directory}/")));
        let generators = of_roots(crates, below)?;
        merge(target, generators);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    struct Fixture {
        components: Vec<String>,
        packages: Vec<String>,
    }

    impl super::Crates for Fixture {
        fn component_roots(&self) -> Vec<String> {
            self.components.clone()
        }
        fn is_package(&self, root: &str) -> bool {
            self.packages.iter().any(|held| held == root)
        }
        fn generators(&self, root: &str) -> Result<Vec<String>, String> {
            Ok(vec![format!("gen:{root}")])
        }
    }

    fn list(value: &Value) -> Vec<String> {
        value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
    }

    #[test]
    fn a_pass_takes_the_generators_below_its_workspace() {
        let corpus: Value = serde_json::from_str(include_str!("../../../🧪️tests/🕸️graph/🧩️release-pass-generators/🔣️.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let authored = if row["dependsOn"].is_array() { row["dependsOn"].clone() } else { json!([]) };
            let mut targets = [("pass".to_owned(), json!({"dependsOn": authored, "metadata": {"semio": {"componentPassV1": {"version": 1, "workspace": row["workspace"]}}}}))];
            let result = super::prepare("play", &mut targets, &Fixture { components: list(&row["roots"]), packages: Vec::new() });
            if row["expected"].is_null() {
                assert!(result.is_err(), "{}", row["name"]);
                continue;
            }
            result.unwrap();
            assert_eq!(targets[0].1["dependsOn"], row["expected"], "{}", row["name"]);
        }
    }

    #[test]
    fn a_release_takes_prerequisites_components_and_job_packages() {
        let corpus: Value = serde_json::from_str(include_str!("release-preparation.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let mut targets = [("build".to_owned(), row["target"].clone())];
            let result = super::prepare("play", &mut targets, &Fixture { components: list(&row["components"]), packages: list(&row["packages"]) });
            if row["expected"].is_null() {
                assert!(result.is_err(), "{}", row["name"]);
                continue;
            }
            result.unwrap();
            assert_eq!(targets[0].1["dependsOn"], row["expected"], "{}", row["name"]);
        }
    }
}
