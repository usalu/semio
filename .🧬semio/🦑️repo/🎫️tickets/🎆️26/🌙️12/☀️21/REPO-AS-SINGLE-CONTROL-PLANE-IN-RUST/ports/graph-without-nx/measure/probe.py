"""🩺️ Adds the measurement hooks of probe.rs to the producer of a compile copy that already carries the split producer crates. Never run on the live tree.

usage: python3 -I probe.py <copy root>
"""
import pathlib
import re
import shutil
import sys

here = pathlib.Path(__file__).resolve().parent
root = pathlib.Path(sys.argv[1]).resolve()
if not (root / ".a571-cloned").exists() and "scratchpad" not in root.parts:
    raise SystemExit("not a compile copy")
graph = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph"
producer = graph / "🏭️native-producer"
shutil.copy(here / "probe.rs", graph / "🧱️native-stage/probe.rs")
PROBE = "semio_framework_repo_graph_native_stage::probe"
stage = graph / "🧱️native-stage/🦀️.rs"
text = stage.read_text(encoding="utf-8")
assert text.count("pub mod native;\n") == 1
stage.write_text(text.replace("pub mod native;\n", "pub mod native;\npub mod probe;\n"), encoding="utf-8")


def edit(name, old, new):
    path = producer / name
    text = path.read_text(encoding="utf-8")
    assert text.count(old) == 1, (name, old, text.count(old))
    path.write_text(text.replace(old, new), encoding="utf-8")


def span(name, step, start, end):
    """Wraps the expression from `start` through `end` in a counted block."""
    path = producer / name
    text = path.read_text(encoding="utf-8")
    assert text.count(start) == 1, (name, start, text.count(start))
    first = text.index(start)
    last = text.index(end, first) + len(end)
    path.write_text(text[:first] + '{ let _probe = ' + PROBE + '::enter("' + step + '"); ' + text[first:last] + " }" + text[last:], encoding="utf-8")


def body(name, step, signature):
    """Counts a whole function body; `signature` is the unique start of its first line."""
    path = producer / name
    text = path.read_text(encoding="utf-8")
    assert text.count(signature) == 1, (name, signature, text.count(signature))
    at = text.index("{\n", text.index(signature)) + 2
    path.write_text(text[:at] + '        let _probe = ' + PROBE + '::enter("' + step + '");\n' + text[at:], encoding="utf-8")


library = "🦀️.rs"
edit(library, "pub mod policy;\n", "pub mod policy;\nuse " + PROBE + ";\n")
span(library, "p.edges", "resolve::edges(&world", "&POLICY.ownerless_project)")
span(library, "p.assemble", "assemble(&world, &set,", "options)?")
span(library, "a.node", "infer::project_node(root, config);", "config)")
span(library, "a.catalogued", "inputs::catalogued(", "&mut session.borrow_mut())")
span(library, "a.document", "assembly::project_document(&owner", "&order)")
span(library, "a.inputs", "inputs::apply(&subject", "&mut project)")
span(library, "a.expandLocks", "assembly::expand_locks(&mut project", "&held)")
edit(library, "        let config = world.configs.get(*root).unwrap_or(&empty);\n        let node = ",
     '        if owners.len() % 500 == 499 { probe::print(&format!("assembling {}/{}", owners.len(), world.owners.len())); }\n'
     "        let config = world.configs.get(*root).unwrap_or(&empty);\n        let node = ")
edit(library, "    let kept: BTreeSet<&str> = owners.iter()", '    let _finish = probe::enter("a.finish");\n    let kept: BTreeSet<&str> = owners.iter()')
edit(library, "    for (key, contract) in &documents {\n",
     '    eprintln!("probe locks={} bytes={} documents={} bytes={}", locks.len(), locks.values().map(String::len).sum::<usize>(), documents.len(), documents.values().map(String::len).sum::<usize>());\n'
     "    for (key, contract) in &documents {\n")
span(library, "s.seal", "seal::seal(&generations(options, root)", 'message(options.language.as_str(), "storeBusy", &[])))?')
span(library, "s.keep", "private_reader::keep(&kept, root", "prepared.began)?")
repaired = "fn build_into(" in (producer / "seal.rs").read_text(encoding="utf-8")
if repaired:
    span("seal.rs", "s.build", "build_into(sealing, threads, cancelled, &Stored(directory))?;", "&Stored(directory))?")
    span("seal.rs", "s.assembly", "sink.assembly(&|out|", "source, before))?")
else:
    span("seal.rs", "s.build", "build(sealing, threads, cancelled)?;", "cancelled)?")
    span("seal.rs", "s.assembly", "assembly::assemble(&members, &global_edges", "serde_json::to_vec(&manifest).map_err(io::Error::from)?.len())")
driver = "../🚚️input-inference/🦀️.rs"
edit(driver, "        let augmented = fields::Facts {", '        let _augment = ' + PROBE + '::enter("i.augment+narrow");\n        let augmented = fields::Facts {')
span(driver, "i.n.generated", "subject.generated.target(&name", "target)?")
span(driver, "i.n.precision", "narrow(&host, &identity", "&mut command_sources)")
span(driver, "i.tools", "facts::tools(workspace", "false)")
span(driver, "i.sources", "(sources(false), sources(true))", "sources(true))")
span(driver, "i.ownerTree", "facts::owner_tree(workspace", "&policy)")
span(driver, "i.exclusions", "facts::output_exclusions(root", '.ok_or("invalid output ownership")?')
span(driver, "i.namedGroups", "named_groups::named_groups(&composed)", "&composed)")
span(driver, "i.nativeGroups", "native_groups::native_groups(&composed)", "&composed)")
span(driver, "i.deduplicate", "named_groups::deduplicate(std::mem::take(inputs)", "root)")
span(driver, "i.compaction", "compaction::compact(&unique", "&terms)")
span(driver, "i.compaction.commands", "compaction::compact(&inputs", "&terms)")
span(driver, "i.interning", "interning::intern(&groups)", "&groups)")
host = "../🎯️input-precision/host.rs"
body(host, "h.manifestParse", "    fn manifest(&self, directory: &str) -> " + ("Arc<Value>" if repaired else "Value") + " {")
body(host, "h.walkManifests", "    fn walk_manifests(&self) -> Vec<String> {")
body(host, "h.resolveImports", "    fn resolved(&self, file: &str) -> Vec<String> {")
body(host, "h.importClosure", "    fn import_closure(&self, entries: &[String]) -> Vec<String> {")
body(host, "h.cargoRoots", "    fn cargo_roots(&self, directory: &str) -> Vec<String> {")
print("probed")
