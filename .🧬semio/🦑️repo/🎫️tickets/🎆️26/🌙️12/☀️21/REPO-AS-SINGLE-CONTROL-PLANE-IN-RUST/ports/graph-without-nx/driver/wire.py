"""🔌️ Writes the driver and its modules into the native producer of a tree and wires them into `assemble`.

usage: python3 -I wire.py <tree root>
"""
import hashlib
import pathlib
import shutil
import sys

ports = pathlib.Path(__file__).resolve().parent.parent
producer = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer"
target = producer / "inputs"
target.mkdir(exist_ok=True)
for name in ["driver/driver.rs", "driver/driver.json", "facts/facts.rs", "facts/facts.json", "interning/interning.rs", "interning/interning.json", "compaction/compaction.rs",
             "compaction/compaction.json", "generator-outputs/generator_outputs.rs", "fields/fields.rs", "fields/fields.json", "named-groups/named_groups.rs", "named-groups/named-groups.json", "native-groups/native_groups.rs", "native-groups/native-groups.json"]:
    shutil.copy(ports / name, target / pathlib.Path(name).name)


def edit(path, old, new):
    text = path.read_text(encoding="utf-8")
    assert text.count(old) == 1, (path.name, old, text.count(old))
    path.write_text(text.replace(old, new), encoding="utf-8")


(target / "precision").mkdir(exist_ok=True)
shutil.copy(ports / "precision/precision.rs", target / "precision.rs")
for name in ["toolchain_targets.rs", "toolchain-targets.json"]:
    shutil.copy(ports / "toolchain-targets" / name, target / name)
for name in ["host.rs", "scan.rs", "precision_case.rs"]:
    shutil.copy(ports / "precision" / name, target / "precision" / name)


shutil.copy(ports / "generated-dependencies/generated_dependencies.rs", target / "generated_dependencies.rs")
shutil.copy(ports / "generated-dependencies/computed-imports.json", target / "computed-imports.json")
shutil.copy(ports / "generated-dependencies/scanner.json", target / "scanner.json")
for folder, stem, case in [("component-targets", "component_targets", None), ("release-preparation", "release_preparation", "release-preparation"), ("script-providers", "script_providers", "script-providers"), ("print-documents", "print_documents", "print-documents")]:
    shutil.copy(ports / folder / f"{stem}.rs", target / f"{stem}.rs")
    if case:
        shutil.copy(ports / folder / f"{case}.json", target / f"{case}.json")


library = producer / "🦀️.rs"
edit(producer / "assembly.rs", "    let mut normalized: Vec<(String, Value)> = Vec::new();\n",
     '    if let Some(stage) = &owner.stage {\n'
     '        if let Some(cargo) = stage.native.cargo(if root == "." { "" } else { root }) {\n'
     '            for (key, target) in crate::inputs::components(root, &cargo.document).map_err(|reason| format!("{name}: {reason}"))? { put(key, target); }\n'
     '        }\n'
     '    }\n'
     '    let script = if owner.owns_script { std::fs::read_to_string(std::path::Path::new(owner.workspace).join(root).join("📜️script.ts")).ok() } else { None };\n'
     '    crate::inputs::toolchain_targets::declare(&mut declared, script.as_deref(), crate::inputs::toolchain_targets::host_platform()).map_err(|reason| format!("{name}:{reason}"))?;\n'
     "    let mut normalized: Vec<(String, Value)> = Vec::new();\n")
edit(producer / "assembly.rs", "    let mut targets = Map::new();\n    for (key, value) in normalized {",
     "    if let Some(stage) = &owner.stage { crate::inputs::release_preparation::prepare(name, &mut normalized, stage.native)?; }\n"
     "    let mut targets = Map::new();\n    for (key, value) in normalized {")
edit(library, "        let project = match assembly::project_document(&owner, &node, config.files.iter().find(|(_, read)| read.manifest[\"format\"] == \"project.json\").map_or(&Value::Null, |(_, read)| &read.manifest[\"declared\"]), cargo.as_deref(), &order) {\n",
     "        let written = config.files.iter().find(|(_, read)| read.manifest[\"format\"] == \"project.json\").map_or(&Value::Null, |(_, read)| &read.manifest[\"declared\"]);\n"
     "        let manifest = serde_json::from_str(&std::fs::read_to_string(Path::new(workspace).join(if root.is_empty() { roster::PROJECT_BASENAME.to_owned() } else { format!(\"{root}/{}\", roster::PROJECT_BASENAME) })).unwrap_or_default()).unwrap_or_default();\n"
     "        let declared = inputs::catalogued(Path::new(workspace), &shown, &manifest, written, &mut session.borrow_mut());\n"
     "        let project = match declared.and_then(|declared| assembly::project_document(&owner, &node, &declared, cargo.as_deref(), &order)) {\n")
edit(library, "pub mod infer;\n", 'pub mod infer;\n#[path = "inputs/driver.rs"]\npub mod inputs;\n')
edit(library, "    let mut locks: BTreeMap<String, String> = BTreeMap::new();\n    for (root, name) in &world.owners {",
     "    let mut locks: BTreeMap<String, String> = BTreeMap::new();\n    let mut documents: BTreeMap<String, String> = BTreeMap::new();\n    let mut inexact: Vec<String> = Vec::new();\n    let walker = inputs::walker(Path::new(workspace), natives.generator_contracts().ok(), world.owners.keys().copied());\n    let rust_sources = semio_framework_repo_cargo_source_set::Memo::default();\n"
     "    let source_set = |root: &str, tests: bool| semio_framework_repo_cargo_source_set::cargo_source_set_with(&rust_sources, Path::new(workspace), root, tests, false);\n    for (root, name) in &world.owners {")
edit(library, '        let order = native::ordered_keys(&std::fs::read_to_string(Path::new(workspace).join(if root.is_empty() { roster::PROJECT_BASENAME.to_owned() } else { format!("{root}/{}", roster::PROJECT_BASENAME) })).unwrap_or_default(), "targets");\n',
     '        let authored = std::fs::read_to_string(Path::new(workspace).join(if root.is_empty() { roster::PROJECT_BASENAME.to_owned() } else { format!("{root}/{}", roster::PROJECT_BASENAME) })).unwrap_or_default();\n'
     '        let (order, group_order) = (native::ordered_keys(&authored, "targets"), native::ordered_keys(&authored, "namedInputs"));\n')
edit(library, "            Ok(mut project) => {\n                let held = session.borrow().locks.clone();",
     '            Ok(mut project) => {\n                let declared: Value = serde_json::from_str(&authored).unwrap_or_default();\n'
     "                let subject = inputs::Subject { workspace: Path::new(workspace), root: &shown, node: &declared, group_order: &group_order, target_order: &order, native_root: &native_root, contracts: natives.generator_contracts().ok(), generated: &walker };\n"
     "                match inputs::apply(&subject, &source_set, &mut session.borrow_mut(), &mut project) {\n                    Ok(published) => documents.extend(published),\n                    Err(reason) => {\n"
     '                        let (source, sha256) = configuration.unwrap_or_default();\n                        unavailable.push(json!({"root": display_root(root), "source": source, "sha256": sha256, "reason": reason}));\n'
     "                        continue;\n                    }\n                }\n                inexact.append(&mut session.borrow_mut().inexact);\n                let held = session.borrow().locks.clone();")
edit(library, "    let package_names: BTreeMap<&str, Vec<&str>>",
     '    let sources = options.closure_root.clone().unwrap_or_else(|| native_directory(Path::new(workspace))).join("build-input-closures");\n'
     '    for (key, contract) in &documents {\n        let path = sources.join(format!("{key}.json"));\n        if !path.exists() { seal::write_atomic(&path, contract.as_bytes())?; }\n    }\n'
     "    seal::write_atomic(&sources.with_file_name(\"generated-dependencies.inexact.json\"), serde_json::json!(inexact).to_string().as_bytes())?;\n"
     "    let package_names: BTreeMap<&str, Vec<&str>>")
edit(producer / "native.rs", "pub literals: BTreeMap<String, Value>, pub locks: BTreeMap<String, String> }", "pub literals: BTreeMap<String, Value>, pub locks: BTreeMap<String, String>, pub inexact: Vec<String> }")
scanner = producer / "imports.rs"
if hashlib.sha256(scanner.read_bytes()).hexdigest() not in ("e5d9e723aef5bebe75bc8ab0601d4ee04aa3694cef60fa1fe7c76c21ac31ad63", hashlib.sha256((ports / "driver/imports.rs").read_bytes()).hexdigest()):
    raise SystemExit("imports.rs changed since driver/imports.rs replaced it: take the change over first")
shutil.copy(ports / "driver/imports.rs", scanner)
manifest = producer / "📦️packages/🦀️rust/Cargo.toml"
edit(manifest, "semio-framework-hash = { workspace = true }\n",
     'semio-framework-hash = { workspace = true }\nsemio-framework-repo-cargo-source-set = { path = "../../../📥️inference/🦀️source-set/📦️packages/🦀️rust" }\n')
for name in ["private_reader.rs", "private-reader.json", "private-reader-texts.json"]:
    shutil.copy(ports / "private-reader" / name, producer / name)
edit(library, "pub mod infer;\n", "pub mod infer;\npub mod private_reader;\n")
edit(library, "started: Instant, timings: Vec<(&'static str, u128)> }", "started: Instant, timings: Vec<(&'static str, u128)>, stamped: Vec<String>, began: std::time::SystemTime }")
edit(library, "    let started = Instant::now();\n    let mut timings", "    let began = std::time::SystemTime::now();\n    let started = Instant::now();\n    let mut timings")
edit(library, "    Ok(Prepared { sealing, graph, edges: edges.len(), reused, read, started, timings })",
     "    let manifests = configs.iter().flat_map(|(at, config)| config.files.iter().map(move |(file, _)| if at.is_empty() { file.clone() } else { format!(\"{at}/{file}\") }));\n"
     "    let stamped = walked.learned.paths().map(str::to_owned).chain(walked.roster.iter().chain(&walked.sources).cloned()).chain(manifests).collect();\n"
     "    Ok(Prepared { sealing, graph, edges: edges.len(), reused, read, started, timings, stamped, began })")
edit(library, '        &|| progress(&message(options.language.as_str(), "storeBusy", &[])))?;\n',
     '        &|| progress(&message(options.language.as_str(), "storeBusy", &[])))?;\n'
     "    let kept = options.output.clone().unwrap_or_else(|| native_directory(root));\n"
     "    let projects: Vec<Value> = prepared.sealing.owners.iter().map(|owner| owner.project.clone()).collect();\n"
     "    private_reader::keep(&kept, root, prepared.stamped.iter().map(String::as_str), &projects, prepared.began)?;\n")
edit(producer / "walk.rs", "impl DirectoryStamps {\n",
     "impl DirectoryStamps {\n    /// 🗂️ The listed directories.\n    pub fn paths(&self) -> impl Iterator<Item = &str> { self.rows.keys().map(String::as_str) }\n\n")

runtime = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime"
edit(runtime / "native_graph.rs", "/// 🏭️ Seals the graph and prints its summary", '''/// 🔭️ Answers `show projects` from the private generation while the tree has not moved since its seal; `None` hands the query to its normal route.
pub(super) fn serve_private_projects(root: &Path, args: &[String], registry: &serde_json::Value, env: &dyn Fn(&str) -> Option<String>) -> Option<i32> {
    use semio_framework_repo_graph_producer::{native_directory, private_reader};
    let mut words = Vec::new();
    let mut given = args.iter().map(String::as_str);
    while let Some(word) = given.next() {
        if word == "--language" { given.next(); } else if !word.starts_with("--language=") { words.push(word); }
    }
    let json = match words.as_slice() { ["show", "projects"] => false, ["show", "projects", "--json"] => true, _ => return None };
    let language = super::message_language(root, registry, args, env).ok()?;
    let projects = match private_reader::read(&native_directory(root), root, std::thread::available_parallelism().map_or(1, usize::from)) {
        private_reader::Answer::Projects(projects) => projects,
        private_reader::Answer::Full(reason) => {
            if reason != "nothing kept" { if let Some(line) = private_reader::full(language, &reason) { eprintln!("{line}"); } }
            return None;
        }
    };
    let mut names: Vec<&str> = projects.iter().filter_map(|project| project["name"].as_str()).collect();
    names.sort_unstable();
    let text = if json { format!("{}\\n", serde_json::json!(names)) } else { names.iter().map(|name| format!("{name}\\n")).collect() };
    if let Some(line) = private_reader::hint(language) { eprintln!("{line}"); }
    let written = WorkerOutput::stdout(&|| false).and_then(|stream| stream.send(text.into_bytes()));
    Some(semio_framework_repo_library_build_graph::native_graph_output::exit(&written, false))
}

/// 🏭️ Seals the graph and prints its summary''')
edit(runtime / "🦀️.rs", "        let requests = native_owner.map(super::entrypoint::native_graph_requests);\n",
     "        if native_owner == Some(\"show\") && input.tail.is_empty() && !selected_runtime && fresh.is_none() {\n"
     "            if let Some(code) = native_graph::serve_private_projects(root, args, &registry.document, &env) { return Some(code); }\n"
     "        }\n"
     "        let requests = native_owner.map(super::entrypoint::native_graph_requests);\n")
print("wired")
