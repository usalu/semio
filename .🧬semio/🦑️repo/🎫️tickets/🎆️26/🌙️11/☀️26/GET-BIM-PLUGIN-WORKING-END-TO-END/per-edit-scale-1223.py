"""Applies the per-edit scaling edits to a tree root and writes one patch per concern against it. Usage: per-edit-scale-1223.py <root> <mode> where mode is apply or diff."""
import difflib, pathlib, sys

A = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
I = A + "/🚪️io/📥️import/🏗️ifc"
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
TOPOLOGY = P + "/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs"
FIXTURE = P + "/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🎛️test-app-artifact-app/🦀️.rs"
LAW = P + "/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎚️selection-modes-verbs-and-hover/🦀️.rs"

def once(text, old, new, path):
    assert text.count(old) == 1, (path, old, text.count(old))
    return text.replace(old, new)

def staged(pass_call, names, indent):
    pad = " " * indent
    return "".join(f"{pad}{name}.extend(std::mem::take(&mut i.model.{name}).into_entries());\n" for name in names)

def declare(names):
    return "".join(f"    let mut {name} = std::collections::BTreeMap::new();\n" for name in names)

def restore(names):
    return "".join(f"    i.model.{name} = {name}.into_iter().collect();\n" for name in names)

def topology(t, p):
    start = t.index("            let checkable = origin == InteractionRevalidateOrigin::DocumentChange && !selected_ids.is_empty();\n")
    end = t.index("            domains.insert(def.id.clone(), topology);\n", start)
    t = t[:start] + """            if selected_ids.is_empty() && hovered_ids.is_empty() {
                continue;
            }
            let checkable = origin == InteractionRevalidateOrigin::DocumentChange && !selected_ids.is_empty();
            let (published, topology) = if def.hierarchy == protocol::HierarchyProvider::Topology {
                let named: std::collections::BTreeSet<&str> = selected_ids.iter().chain(&hovered_ids).map(String::as_str).collect();
                match self.app_interaction_topology().await?.domains.get(&def.id) {
                    Some(full) => (!full.ordered.is_empty(), protocol::DomainTopology { ordered: full.ordered.iter().filter(|node| named.contains(node.id.as_str())).cloned().collect() }),
                    None => (false, protocol::DomainTopology::default()),
                }
            } else {
                let resolved = self.resolve_domain_topology(def, selected_ids.into_iter().chain(hovered_ids)).await?;
                (!resolved.ordered.is_empty(), resolved)
            };
            if !published && !checkable {
                continue;
            }
""" + t[end:]
    return once(t, "    /// 🧹 Builds the `InteractionTopology` `validate_state`'s PRUNING (existence-check) use needs —\n", "    /// 🧹 Builds the `InteractionTopology` `validate_state`'s PRUNING (existence-check) use needs —\n    /// only for domains that carry a selection or a hover, and of an app-published topology only those named nodes, so an edit with nothing named never walks the document —\n", p)

def fixture(t, p):
    t = once(t, "/// 🎛️ Test app artifact app: the full `ArtifactApp` implementation of the test app.\n", "/// 🎛️ Test app artifact app: the full `ArtifactApp` implementation of the test app.\n\nthread_local! {\n    /// 🔢️ How often this thread asked the test app for its whole interaction topology.\n    pub static TOPOLOGY_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };\n}\n", p)
    return once(t, "-> Result<InteractionTopology, semio_framework_value::ValueError> {\n            let mut domains = BTreeMap::new();\n            let ordered = if doc.snapshot.label.is_empty()", "-> Result<InteractionTopology, semio_framework_value::ValueError> {\n            TOPOLOGY_BUILDS.with(|builds| builds.set(builds.get() + 1));\n            let mut domains = BTreeMap::new();\n            let ordered = if doc.snapshot.label.is_empty()", p)

def law(t, p):
    anchor = "    /// 🧹️ `TestApp::interaction_topology` reports NO ids once `label` is empty again"
    test = t[t.index("    async fn validate_state_prunes_a_stale_selection_id_after_the_document_deletes_it() {"):]
    head = test[test.index("{\n") + 2:test.index("        let mut app = interaction_app_under_test")]
    tail = test[test.index("        artifact_app_laws::close_registered_fixture_app"):test.index("result\n    }\n", test.index("        artifact_app_laws::close_registered_fixture_app")) + len("result\n    }\n")]
    body = """        let mut app = interaction_app_under_test(mounted_policy, &mut identity).await;
        let builds = || semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TOPOLOGY_BUILDS.with(std::cell::Cell::get);
        app.dispatch_typed(TestCommand::SetLabel { value: "seed".into() }, &meta(), &mut identity,cx).await.expect("seed label");
        let unnamed = builds();
        app.dispatch_typed(TestCommand::SetLabel { value: "other".into() }, &meta(), &mut identity,cx).await.expect("edit with nothing selected");
        assert_eq!(builds(), unnamed, "nothing is selected or hovered, so the document is not walked");
        reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, Some(&interaction_target_args(json!({ "domainId": "items", "merge": "replace", "method": "pick" }), "item-1")), &mut identity, cx).await;
        let picked = builds();
        app.dispatch_typed(TestCommand::SetLabel { value: "third".into() }, &meta(), &mut identity,cx).await.expect("edit with a selection");
        assert!(builds() > picked, "a selection is checked against the edited document");
        assert_eq!(app.interaction_state().await.selection.get("items").map(|selection| selection.ids.clone()), Some(vec!["item-1".to_string()]));

"""
    new = "    /// 📏️ An edit with nothing selected or hovered never asks the app for its topology, whose size grows with the document.\n    #[semio_framework_async_macros::async_test]\n    async fn an_edit_with_nothing_named_does_not_walk_the_document() {\n" + head + body + tail + "\n"
    return once(t, anchor, new + anchor, p)

def walls(t, p):
    t = once(t, "pub async fn read(i: &mut Import<'_>) {\n    for entity", "pub async fn read(i: &mut Import<'_>) {\n" + declare(["walls"]) + "    let mut opened = std::collections::BTreeMap::new();\n" + "    for entity", p)
    t = once(t, "            wall(i, instance.id, args, entity);\n", "            wall(i, instance.id, args, entity);\n" + staged(None, ["walls"], 12), p)
    t = once(t, "    let voids: Vec<(u64, Vec<u64>)> = i.doc.index.voids.iter().map(", restore(["walls"]) + "    let voids: Vec<(u64, Vec<u64>)> = i.doc.index.voids.iter().map(", p)
    first = "            opening(i, host, opening_ifc);\n" + "            opened.extend(std::mem::take(&mut i.model.openings).into_entries());\n" + "        }\n    }\n" + "    i.model.openings = opened.into_iter().collect();\n" + "}\n"
    old = "            opening(i, host, opening_ifc);\n        }\n    }\n}\n"
    assert t.count(old) == 2, (p, t.count(old))
    t = t.replace(old, first)
    return once(t, "pub async fn read_curtain_openings(i: &mut Import<'_>) {\n", "pub async fn read_curtain_openings(i: &mut Import<'_>) {\n" + "    let mut opened = std::collections::BTreeMap::new();\n", p)

def elements(t, p):
    names = ["slabs", "columns", "beams", "spaces"]
    t = once(t, "pub async fn read(i: &mut Import<'_>) {\n", "pub async fn read(i: &mut Import<'_>) {\n" + declare(names), p)
    for call, name in [("slab", "slabs"), ("column", "columns"), ("beam", "beams"), ("space", "spaces")]:
        old = f"        {call}(i, instance.id, args);\n    }}\n"
        t = once(t, old, f"        {call}(i, instance.id, args);\n" + staged(None, [name], 8) + "    }\n", p)
    return once(t, "        grid(i, instance.id, args);\n    }\n", "        grid(i, instance.id, args);\n    }\n" + restore(names), p)

def components(t, p):
    names = ["components", "component_overrides"]
    t = once(t, "    let mut known: BTreeMap<String, String> = BTreeMap::new();\n    for class in OCCURRENCES {", "    let mut known: BTreeMap<String, String> = BTreeMap::new();\n" + declare(names) + "    for class in OCCURRENCES {", p)
    return once(t, "            i.ids.insert(instance.id, id);\n        }\n    }\n", "            i.ids.insert(instance.id, id);\n" + staged(None, names, 12) + "        }\n    }\n" + restore(names), p)

def mep(t, p):
    names = ["mep_elements"]
    t = once(t, "    let systems = assignments(i);\n    for class in SEGMENTS {", "    let systems = assignments(i);\n" + declare(names) + "    for class in SEGMENTS {", p)
    return once(t, "            i.ids.insert(instance.id, id);\n        }\n    }\n", "            i.ids.insert(instance.id, id);\n" + staged(None, names, 12) + "        }\n    }\n" + restore(names), p)

def data(t, p):
    t = once(t, "    let imported: Vec<(u64, String)> = i.ids.iter().map(|(ifc, id)| (*ifc, id.clone())).collect();\n", "    let imported: Vec<(u64, String)> = i.ids.iter().map(|(ifc, id)| (*ifc, id.clone())).collect();\n    let mut properties: std::collections::BTreeMap<_, _> = std::mem::take(&mut i.model.properties).into_entries().collect();\n", p)
    for pad in [16]:
        old = (" " * pad) + "if !i.model.properties.contains_key(&id) {\n" + (" " * (pad + 4)) + "i.model.properties.cold_insert(id.clone(), Default::default());\n" + (" " * pad) + "}\n" + (" " * pad) + "if let Some(sets) = i.model.properties.get_mut(&id) {\n" + (" " * (pad + 4)) + "sets.cold_insert(name, rows);\n" + (" " * pad) + "}\n"
        assert t.count(old) == 2, (p, t.count(old))
        t = t.replace(old, (" " * pad) + "properties.entry(id.clone()).or_insert_with(Default::default).cold_insert(name, rows);\n")
    t = once(t, "    read_classifications(i);\n", "    i.model.properties = properties.into_iter().collect();\n    read_classifications(i);\n", p)
    t = once(t, "    for (object, references) in attached {\n", "    let mut classifications: std::collections::BTreeMap<_, _> = std::mem::take(&mut i.model.classifications).into_entries().collect();\n    for (object, references) in attached {\n", p)
    t = once(t, """            if !i.model.classifications.contains_key(&holder) {
                i.model.classifications.cold_insert(holder.clone(), Default::default());
            }
            let Some(held) = i.model.classifications.get_mut(&holder) else { continue };
""", """            let held = classifications.entry(holder.clone()).or_insert_with(Default::default);
""", p)
    start = t.index("    let mut classifications: std::collections::BTreeMap")
    end = t.index("//#endregion 🔖️Classifications", start)
    block = once(t[start:end], "        }\n    }\n}\n", "        }\n    }\n    i.model.classifications = classifications.into_iter().collect();\n}\n", p)
    return t[:start] + block + t[end:]

PATCHES = {
    "per-edit-topology-1223.patch": [(TOPOLOGY, topology), (FIXTURE, fixture), (LAW, law)],
    "ifc-import-staged-1223.patch": [(I + "/🧱️walls/🦀️.rs", walls), (I + "/🏗️elements/🦀️.rs", elements), (I + "/🪑️components/🦀️.rs", components), (I + "/🌀️mep/🦀️.rs", mep), (I + "/🧬️data/🦀️.rs", data)],
}

root, mode, out = pathlib.Path(sys.argv[1]).expanduser(), sys.argv[2], pathlib.Path(__file__).parent
for patch, edits in PATCHES.items():
    changed = []
    for path, edit in edits:
        before = (root / path).read_text()
        changed.append((path, before, edit(before, path)))
    if mode == "apply":
        for path, _, after in changed:
            (root / path).write_text(after)
    else:
        (out / patch).write_text("".join("".join(difflib.unified_diff(before.splitlines(True), after.splitlines(True), "a/" + path, "b/" + path)) for path, before, after in changed))
    print(patch, "ok")
