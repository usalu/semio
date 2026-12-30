//! 🔎️ Gathers what the group composition reads from the tree. Oracle: the first part of `inferProjectInputs` of the TypeScript producer.

use serde_json::{json, Value};
use std::path::Path;

fn strings<'a>(value: &'a Value) -> impl Iterator<Item = &'a str> { value.as_array().into_iter().flatten().filter_map(Value::as_str) }

/// 🧭️ The project root up to its first delivery scope directory.
pub fn owner_of<'a>(root: &'a str, scopes: &Value) -> &'a str { strings(scopes).filter_map(|name| root.find(&format!("/{name}/"))).min().map_or(root, |at| &root[..at]) }

/// 🪛️ The toolchains a target dependency activates, sorted.
fn activated(targets: &Value, toolchains: &Value) -> Vec<String> {
    let provisioners: Vec<&str> = targets.as_object().into_iter().flatten()
        .flat_map(|(_, target)| target["dependsOn"].as_array().into_iter().flatten())
        .filter_map(|dependency| dependency.as_str().or_else(|| dependency["target"].as_str()))
        .map(|name| name.rsplit(':').next().unwrap_or(name)).collect();
    let mut found: Vec<String> = toolchains.as_object().into_iter().flatten().filter(|(_, contract)| strings(&contract["activatedBy"]).any(|name| provisioners.contains(&name))).map(|(tool, _)| tool.clone()).collect();
    found.sort();
    found
}

fn entries(directory: &Path) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = std::fs::read_dir(directory).into_iter().flatten().flatten()
        .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.file_type().ok()?.is_dir()))).collect();
    found.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    found
}

/// 🧰️ The toolchains of a project in the order the producer composes them. `go_script` says whether the project script drives Go.
pub fn tools(workspace: &Path, root: &str, targets: &Value, toolchains: &Value, go_script: bool) -> Vec<String> {
    let directory = workspace.join(root);
    let has = |file: &str| directory.join(file).exists();
    let target = |name: &str| !targets[name].is_null();
    let nested = root != "." && !root.is_empty();
    let mut found = vec!["javascript".to_owned()];
    let cargo = has("Cargo.toml") || target("wasm");
    if cargo { found.push("cargo".into()); }
    if target("wasm") || target("extension-package") || cargo && target("package") { found.push("wasm".into()); }
    let owner = root.split("/📦️packages/").next().unwrap_or(root);
    if has("go.mod") || (root.contains("🐹️go") || go_script) && workspace.join(owner).join("go.mod").exists() { found.push("go".into()); }
    if nested && has("pyproject.toml") { found.push("python".into()); }
    if entries(&directory).iter().any(|(name, _)| [".csproj", ".fsproj", ".vsproj"].iter().any(|suffix| name.ends_with(suffix))) { found.push("dotnet".into()); }
    if nested && has("CMakeLists.txt") { found.push("cmake".into()); }
    for tool in activated(targets, toolchains) { if !found.contains(&tool) { found.push(tool); } }
    found
}

/// 🌳️ The owner tree globs of a delivery scope, split into the shared ones and those of the private directories of its owner view. `policy` carries `ownerViews`, `generatedDirectories` and `opaquePrefixes`.
pub fn owner_tree(workspace: &Path, owner: &str, tools: &[String], native: bool, policy: &Value) -> (Vec<String>, Vec<String>) {
    let has = |tool: &str| tools.iter().any(|held| held == tool);
    let extensions = if native { "{json,semio,wit,wgsl,glsl,h,c,cpp,ts,tsx,js,jsx,mjs,cjs,css,scss,html,svg,sql}" }
        else if has("cargo") { "{rs,toml,json,semio,wit,wgsl,glsl,h,c,cpp,ts,tsx,js,jsx,mjs,cjs,css,scss,html,svg,sql}" }
        else if has("go") { "{go,mod,sum,json,ts}" }
        else if has("dotnet") { "{cs,fs,vb,csproj,fsproj,vbproj,props,targets,resx,json}" }
        else if has("python") { "{py,pyi,toml,json}" }
        else { "{ts,tsx,js,jsx,mjs,cjs,json,css,scss,html,svg,semio}" };
    let Some(view) = policy["ownerViews"].as_array().into_iter().flatten().find(|row| row["owner"] == owner) else {
        return (vec![format!("{{workspaceRoot}}/{owner}/**/*.{extensions}")], Vec::new());
    };
    let (mut shared, mut private, mut files) = (Vec::new(), Vec::new(), false);
    for (name, directory) in entries(&workspace.join(owner)) {
        let opaque = strings(&policy["opaquePrefixes"]).any(|prefix| name.starts_with(prefix));
        if name.starts_with('.') || opaque || strings(&policy["generatedDirectories"]).any(|generated| generated == name) { continue; }
        if !directory {
            files = true;
            continue;
        }
        let glob = format!("{{workspaceRoot}}/{owner}/{name}/**/*.{extensions}");
        if strings(&view["private"]).any(|held| held == name) { private.push(glob); } else { shared.push(glob); }
    }
    if files { shared.push(format!("{{workspaceRoot}}/{owner}/*.{extensions}")); }
    (shared, private)
}

/// 🚫️ Whether an input can read below the output path.
fn overlaps(output: &str, inputs: &[String], root: &str) -> bool {
    inputs.iter().any(|input| {
        if !input.starts_with("{projectRoot}/") && !input.starts_with("{workspaceRoot}/") { return false; }
        let prefix_of_root = if root == "." { String::new() } else { format!("{root}/") };
        let source = input.replace("{projectRoot}/", &prefix_of_root).replace("{workspaceRoot}/", "");
        let prefix = match source.find(['!', '*', '?', '{', '}', '[', ']']) { Some(at) => source[..at].rsplit_once('/').map_or("", |(head, _)| head), None => source.as_str() };
        prefix.is_empty() || output == prefix || output.starts_with(&format!("{prefix}/")) || prefix.starts_with(&format!("{output}/"))
    })
}

fn owned(path: &str, root: &str) -> bool { root == "." || path == root || path.starts_with(&format!("{root}/")) }

/// 🧹️ The exclusions of the declared outputs that lie inside a source scope, in the authored target order the caller passes them in. A generated or opaque directory of the project or its owner is excluded already. `None` for an output that leaves the workspace.
pub fn output_exclusions(root: &str, owner: &str, outputs: &[&str], scopes: &[String], policy: &Value) -> Option<Vec<Value>> {
    let mut found = Vec::new();
    for output in outputs {
        let path = if let Some(rest) = output.strip_prefix("{projectRoot}/") { if root == "." { rest.to_owned() } else { format!("{root}/{rest}") } }
            else if let Some(rest) = output.strip_prefix("{workspaceRoot}/") { rest.to_owned() }
            else { continue; };
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split('/') { match part { "" | "." => {} ".." => { parts.pop()?; } other => parts.push(other) } }
        let path = parts.join("/");
        if path.is_empty() { return None; }
        if !overlaps(&path, scopes, root) { continue; }
        let opaque = path.split('/').any(|part| strings(&policy["opaquePrefixes"]).any(|prefix| part.starts_with(prefix)));
        if opaque || (owned(&path, root) || owned(&path, owner)) && path.split('/').any(|part| strings(&policy["generatedDirectories"]).any(|generated| generated == part)) { continue; }
        found.extend([json!(format!("!{{workspaceRoot}}/{path}")), json!(format!("!{{workspaceRoot}}/{path}/**/*"))]);
        if owned(&path, root) {
            let local = if root == "." { path.as_str() } else { path.strip_prefix(&format!("{root}/")).unwrap_or("") };
            found.extend([json!(format!("!{{projectRoot}}/{local}")), json!(format!("!{{projectRoot}}/{local}/**/*"))]);
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn the_shared_cases_gather() {
        let corpus: Value = serde_json::from_str(include_str!("facts.json")).unwrap();
        let workspace = std::env::temp_dir().join(format!("semio-input-facts-{}", std::process::id()));
        for file in corpus["files"].as_array().unwrap() {
            let path = workspace.join(file.as_str().unwrap());
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
        }
        for case in corpus["cases"].as_array().unwrap() {
            let root = case["root"].as_str().unwrap();
            let owner = super::owner_of(root, &corpus["scopes"]);
            assert_eq!(owner, case["owner"], "{root}");
            let tools = super::tools(&workspace, root, &case["targets"], &corpus["toolchains"], false);
            assert_eq!(serde_json::json!(tools), case["tools"], "{root}");
            let (shared, private) = super::owner_tree(&workspace, owner, &tools, false, &corpus["policy"]);
            assert_eq!(serde_json::json!([shared, private]), case["ownerTree"], "{root}");
            let scopes = vec!["{projectRoot}/**/*".to_owned()];
            let outputs: Vec<&str> = case["targets"]["build"]["outputs"].as_array().unwrap().iter().map(|output| output.as_str().unwrap()).collect();
            assert_eq!(serde_json::json!(super::output_exclusions(root, owner, &outputs, &scopes, &corpus["policy"]).unwrap()), case["exclusions"], "{root}");
        }
        std::fs::remove_dir_all(workspace).unwrap();
    }
}
