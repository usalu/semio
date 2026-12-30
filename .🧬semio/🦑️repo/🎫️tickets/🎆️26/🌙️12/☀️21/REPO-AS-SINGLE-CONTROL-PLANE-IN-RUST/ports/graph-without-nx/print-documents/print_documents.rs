//! 🖨️ The per-document build and watch targets of a Print catalogue and the two collection targets.
//! Oracle: `printDocumentTargets`; cases: `print-documents.json`.

use serde_json::{json, Value};

const SCRIPT: &str = "📜️script.ts";
const STYLING: &str = "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔣️.json";

/// 🌲️ What the catalogue needs from the project and the workspace; `intern` names one shared input group.
pub struct Facts<'a> {
    pub root: &'a str,
    pub catalog_path: &'a str,
    pub targets: &'a Value,
    pub command_inputs: &'a dyn Fn(&str) -> Vec<String>,
    pub scope_config: &'a str,
    pub is_directory: &'a dyn Fn(&str) -> Result<bool, String>,
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

fn relative(from: &str, to: &str) -> String {
    let (from, to): (Vec<&str>, Vec<&str>) = (from.split('/').collect(), to.split('/').collect());
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    std::iter::repeat("..").take(from.len() - shared).chain(to[shared..].iter().copied()).collect::<Vec<_>>().join("/")
}

fn identifier(id: &str) -> bool {
    id.split('-').enumerate().all(|(at, part)| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || at > 0 && c.is_ascii_digit()))
}

fn literal(facts: &Facts<'_>, product: &str, path: &str, kind: &str) -> Result<String, String> {
    if path.is_empty() || path.contains('\\') || path.starts_with('/') || path.split('/').any(|part| matches!(part, "." | ".." | "")) {
        return Err(format!("Invalid Print {kind}: {path}"));
    }
    let full = format!("{product}/{path}");
    Ok(format!("{{workspaceRoot}}/{full}{}", if (facts.is_directory)(&full)? { "/**/*" } else { "" }))
}

fn source(mut target: Value) -> Value {
    target["metadata"]["semio"]["execution"] = json!({"version": 1, "kind": "source"});
    target
}

/// 📄️ The targets the catalogue adds or replaces.
pub fn declare(facts: &Facts<'_>, catalog: &Value, intern: &mut dyn FnMut(Vec<Value>) -> String) -> Result<Vec<(String, Value)>, String> {
    let path = facts.catalog_path;
    let invalid = || format!("Invalid Print catalog: {path}");
    let (libraries, documents) =
        (catalog["librarySources"].as_array().filter(|list| !list.is_empty()).ok_or_else(invalid)?, catalog["documents"].as_array().filter(|list| !list.is_empty()).ok_or_else(invalid)?);
    if catalog["version"] != 1 {
        return Err(invalid());
    }
    let compiler = parent(parent(path));
    let product = parent(parent(compiler));
    let script = format!("{compiler}/{SCRIPT}");
    let command = format!("repo {}", relative(facts.root, &script));
    let fonts = &facts.targets["fonts"];
    let slot = fonts["outputs"][0].as_str().and_then(|output| output.strip_suffix("/fonts")).ok_or("Print fonts output must name its mode slot")?;
    let workspace = |path: String| json!(format!("{{workspaceRoot}}/{path}"));
    let mut inputs: Vec<Value> = (facts.command_inputs)(&script).into_iter().map(&workspace).collect();
    inputs.extend(fonts["inputs"].as_array().cloned().unwrap_or_default());
    inputs.extend([workspace(path.to_owned()), workspace(format!("{compiler}/🔧️toolchain/**/*")), workspace(format!("{compiler}/📚️bundle/🔒️dependencies.json"))]);
    for library in libraries {
        inputs.push(json!(literal(facts, product, library.as_str().unwrap_or_default(), "library source")?));
    }
    inputs.extend([
        workspace(STYLING.to_owned()),
        workspace(facts.scope_config.to_owned()),
        json!({"externalDependencies": ["pdfjs-dist", "sharp"]}),
        json!({"runtime": "bun --version"}),
        json!({"runtime": "node -p \"process.platform.concat(process.arch)\""}),
    ]);
    let shared = intern(inputs);
    let (mut found, mut ids, mut sources) = (Vec::new(), Vec::new(), Vec::new());
    for document in documents {
        let (id, tex, collection) = (document["id"].as_str().unwrap_or_default(), document["texPath"].as_str().unwrap_or_default(), document["collection"].as_str().unwrap_or_default());
        if !identifier(id) || ids.contains(&id) || sources.contains(&tex) || !matches!(collection, "templates" | "visualizations") {
            return Err(format!("Invalid Print document owner: {id}"));
        }
        ids.push(id);
        sources.push(tex);
        let mut paths: Vec<&str> = vec![tex];
        for path in document["sources"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        let mut inputs = vec![json!(shared)];
        for path in paths {
            inputs.push(json!(literal(facts, product, path, "source")?));
        }
        found.push((
            format!("build-{id}"),
            source(json!({"executor": "repo:script", "cache": true, "outputs": [format!("{slot}/documents/print/{id}")], "inputs": inputs,
            "dependsOn": ["fonts", "deps-tectonic", "deps-tex", "generate"], "options": {"cwd": facts.root, "command": format!("{command} build {id}"), "forwardAllArgs": false}})),
        ));
        found.push((
            format!("watch-{id}"),
            source(json!({"executor": "repo:script", "cache": false, "continuous": true, "outputs": [], "dependsOn": [format!("build-{id}")],
            "options": {"cwd": facts.root, "command": format!("{command} watch"), "forwardAllArgs": false}})),
        ));
    }
    for (name, collection) in [("build", "templates"), ("build-viz", "visualizations")] {
        let mut target = facts.targets[name].clone();
        if !target.is_object() {
            target = json!({});
        }
        target["cache"] = json!(false);
        target["outputs"] = json!([]);
        target["dependsOn"] =
            documents.iter().filter(|document| document["collection"] == collection).map(|document| json!(format!("build-{}", document["id"].as_str().unwrap_or_default()))).collect();
        found.push((name.to_owned(), source(target)));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_shared_case_declares_every_document() {
        let case: Value = serde_json::from_str(include_str!("print-documents.json")).unwrap();
        let listed = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let (command_inputs, directories) = (listed("commandInputs"), listed("directories"));
        let facts = super::Facts {
            root: case["root"].as_str().unwrap(),
            catalog_path: case["catalogPath"].as_str().unwrap(),
            targets: &case["targets"],
            scope_config: "bunfig.toml",
            command_inputs: &|_| command_inputs.clone(),
            is_directory: &|path| Ok(directories.iter().any(|held| held == path)),
        };
        let mut shared = Vec::new();
        let targets = super::declare(&facts, &case["catalog"], &mut |inputs| {
            shared = inputs;
            "shared".to_owned()
        })
        .unwrap();
        assert_eq!(Value::Array(shared), case["expectedShared"]);
        assert_eq!(Value::Object(targets.into_iter().collect()), case["expected"]);
        for catalog in case["refused"].as_array().unwrap() {
            assert!(super::declare(&facts, catalog, &mut |_| "shared".to_owned()).is_err(), "{}", json!(catalog));
        }
    }
}
