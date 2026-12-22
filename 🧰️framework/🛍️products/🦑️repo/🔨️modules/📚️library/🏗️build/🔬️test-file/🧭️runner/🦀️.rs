//! 🧭️ Selects native test runners from bounded, physically admitted inputs.

use semio_framework_toml_syntax::Value as Toml;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[path = "🗂️workspace/🦀️.rs"]
pub(super) mod workspace;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub(super) enum Selection {
    Go { directory: String, manifest: String, program: &'static str, arguments: Vec<String> },
    Cargo { #[serde(rename = "crate")] crate_: String, kind: &'static str, target: Option<String>, manifest: String, program: &'static str, arguments: Vec<String> },
}

impl Selection {
    pub(super) fn command(&self) -> String {
        let (program, args) = match self {
            Self::Go { program, arguments, .. } | Self::Cargo { program, arguments, .. } => (program, arguments),
        };
        format!("{program} {}", args.join(" "))
    }
}

pub(super) fn ancestors(file: &str) -> impl Iterator<Item = &str> {
    let directory = file.rsplit_once('/').map_or(".", |(parent, _)| parent);
    std::iter::successors(Some(directory), |parent| {
        (*parent != ".").then(|| parent.rsplit_once('/').map_or(".", |(base, _)| base))
    })
}

fn join(directory: &str, name: &str) -> String {
    if directory == "." { name.to_owned() } else { format!("{directory}/{name}") }
}

pub(super) fn case_feature(file: &str, tests: &str) -> Option<String> {
    let (case, name) = file.rsplit_once('/')?;
    let (collection, _) = case.rsplit_once('/')?;
    (collection.rsplit('/').next()? == tests && matches!(name, "🦀️.rs" | "🐹️.go"))
        .then(|| join(case, "🥒️.feature"))
}

type Read<'a> = dyn FnMut(&str) -> Option<Option<String>> + 'a;

#[derive(Default)]
pub(super) struct GoManifestObservations{
    manifests:HashMap<String,bool>,
}

impl GoManifestObservations{
    pub(super) fn select(&mut self,file:&str,name:&str,observe:&mut dyn FnMut(&str)->Option<bool>,cancelled:&dyn Fn()->bool)->Option<Option<Selection>>{
        let package=ancestors(file).next()?;
        for directory in ancestors(file){
            if cancelled(){return None;}
            let manifest=join(directory,name);
            let found=match self.manifests.get(&manifest){
                Some(found)=>*found,
                None=>{
                    if self.manifests.len()>=workspace::manifest_path_limit(){return None;}
                    let found=observe(&manifest)?;
                    self.manifests.insert(manifest.clone(),found);
                    found
                }
            };
            if found{
                let argument=if package==directory{".".to_owned()}else{
                    let below=if directory=="."{package}else{package.strip_prefix(directory)?.strip_prefix('/')?};
                    format!("./{below}")
                };
                return Some(Some(Selection::Go{
                    directory:directory.to_owned(),manifest,program:"go",arguments:vec!["test".into(),argument],
                }));
            }
        }
        Some(None)
    }
}

fn quoted_field<'a>(source: &'a str, header: &str, key: &str) -> Option<&'a str> {
    let mut matched = false;
    let mut value = None;
    for line in source.lines().map(str::trim) {
        if line.starts_with('[') { matched = line == header; }
        if !matched { continue; }
        let Some((name, raw)) = line.split_once('=') else { continue; };
        if name.trim() != key { continue; }
        let (text, end) = raw.trim().strip_prefix('"')?.split_once('"')?;
        if text.contains('\\') || !end.trim().is_empty() && !end.trim().starts_with('#') { return None; }
        value = Some(text);
    }
    value
}

/// 🌱️ Selects Cargo only when the physical manifest proves a single-package workspace and no competing test module can own the file.
pub(super) fn cargo(file: &str, rules: &Value, evidence: &mut workspace::Evidence, read: &mut Read<'_>, absent: &dyn Fn(&str) -> bool, cancelled: &dyn Fn() -> bool) -> Option<Option<Selection>> {
    let manifest_name = rules["manifest"].as_str()?;
    let locations = rules["manifestLocations"].as_array()?;
    let mut found = None;
    for directory in ancestors(file) {
        for location in locations {
            if cancelled() { return None; }
            let owner = if location == "." { directory.to_owned() } else { join(directory, location.as_str()?) };
            let manifest = join(&owner, manifest_name);
            let Some(observation)=evidence.manifest_observation(&manifest,read,cancelled)? else{continue;};
            if observation.document.get("package").absent() { continue; }
            if found.is_some() { return None; }
            found=Some((manifest,owner,observation));
        }
    }
    let Some((manifest,owner,observation))=found else{return Some(None);};
    let document=&observation.document;
    let package = document.get("package");
    let workspace = document.get("workspace");
    let members = workspace.get("members");
    let single = members.absent() || matches!(members, Toml::Array(items)
        if matches!(items.as_slice(), [Toml::Text(dot)] if dot == "."));
    let excludes=workspace.get("exclude");
    let clear=excludes.absent()||matches!(excludes,Toml::Array(items) if items.is_empty());
    if workspace.absent() || !workspace.get("metadata").absent() || !package.get("workspace").absent() || !single || !clear {
        return None;
    }
    let crate_name = package.get("name").text()?;
    if !observation.package_name_quoted{return None;}
    let lib = document.get("lib");
    let library_tests = lib.get("test");
    let autolib = package.get("autolib");
    let declared_path = lib.get("path");
    let path = if declared_path.absent() {
        "src/lib.rs"
    } else {
        let path = declared_path.text()?.trim_start_matches("./");
        if path.contains(['\\', ':']) || path.split('/').any(|part| matches!(part, "" | "." | "..")) { return None; }
        if file != join(&owner, path) || !document.get("test").absent()
            || !matches!(package.get("autotests"), Toml::Flag(false)) && !absent(&join(&owner, "tests")) { return None; }
        path
    };
    let library_root = file == join(&owner, path)
        && (!lib.absent() || autolib.absent() || autolib.flag())
        && (library_tests.absent() || library_tests.flag());
    let tests = document.get("test");
    let selection = match tests.items() {
        [] if tests.absent() => {
            if library_root {
                None
            } else {
                let relative = file.strip_prefix(&join(&owner, "tests/"))?;
                let autotests = package.get("autotests");
                if !autotests.absent() && !autotests.flag() { return None; }
                let (name, other) = match relative.split_once('/') {
                    Some((name, "main.rs")) => (name, format!("tests/{name}.rs")),
                    None => {
                        let name = relative.strip_suffix(".rs")?;
                        (name, format!("tests/{name}/main.rs"))
                    }
                    _ => return None,
                };
                if name.is_empty() || name.starts_with('.') || read(&join(&owner, &other))?.is_some() { return None; }
                Some(name.to_owned())
            }
        }
        [test] => {
            if !test.get("required-features").items().is_empty() { return None; }
            let name = test.get("name").text()?;
            let path = test.get("path").text()?;
            if !observation.test_name_quoted||!observation.test_path_quoted
                || path.split('/').any(|piece| matches!(piece, "" | "." | "..")) || path.contains(['\\', ':'])
                || join(&owner, path) != file { return None; }
            if library_root { return None; }
            Some(name.to_owned())
        }
        _ => return None,
    };
    let mut arguments = rules["arguments"].as_array()?.iter().map(|value| value.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
    arguments.extend(["test".into(), "--manifest-path".into(), manifest.clone(), "-p".into(), crate_name.to_owned()]);
    let kind = if let Some(target) = &selection { arguments.extend(["--test".into(), target.clone()]); "test" }
        else { arguments.push("--lib".into()); "lib" };
    Some(Some(Selection::Cargo {
        crate_: crate_name.to_owned(), kind, target: selection, manifest, program: "repo", arguments,
    }))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
