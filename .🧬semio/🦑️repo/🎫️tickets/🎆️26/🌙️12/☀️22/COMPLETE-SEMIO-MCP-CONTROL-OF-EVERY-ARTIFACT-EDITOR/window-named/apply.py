"""🏷️ A head whose named changes hold an omitted edit gives no window (the ledger would name an edit the guest does not hold), so
such a document loads whole. The law says so, lifts the two marks for windows that are given now (undo then a new edit,
reordered edit) and demands a clean refusal of a damaged old record. After window-observations. `--check`, `--root <tree>`."""
import pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
window = store / "🚪️io/📝️text/🪟️load-window/🦀️.rs"
folder = store / "🧪️tests/🧪️supersede-replay/🪟️window-load"
law, cases = folder / "🦀️.rs", folder / "🔣️.json"
texts = {path: path.read_text() for path in (window, law, cases)}

def replace(path, old, new, count=1):
    assert texts[path].count(old) == count, (path.parent.name, old[:80], texts[path].count(old))
    texts[path] = texts[path].replace(old, new)

if "names an omitted edit" in texts[window]:
    print("applied already")
    raise SystemExit

replace(window, "/// head, with nothing to leave out, or while the head's history has an undone, reordered or redoable edit.", "/// head, with nothing to leave out, while the head's history has a redoable edit, or when a named change names an omitted edit.")
replace(window, "    let applied = state.applied(window.log.edits.iter().map(|edit| edit.id.as_str()));\n", "    if state.position.changes.iter().any(|change| change.edit_ids.iter().any(|id| covered.contains(id))) {\n        return None;\n    }\n    let applied = state.applied(window.log.edits.iter().map(|edit| edit.id.as_str()));\n")

def case(name, edit):
    start = texts[cases].index(f'"name": "{name}",')
    end = texts[cases].find('"name":', start + 8)
    end = len(texts[cases]) if end < 0 else end
    texts[cases] = texts[cases][:start] + edit(texts[cases][start:end]) + texts[cases][end:]

named = "a history with a named change is loaded whole: its ledgers name edits a window leaves out"
for name in ("checkpoint", "alternative"):
    case(name, lambda block: block.replace('",', f'",\n   "whole": "{named}",', 1))
for name, records in (("undo-then-a-new-edit", '"records": 4,'), ("reordered-edit", "")):
    def lift(block, records=records):
        lifted, found = re.subn(r'\n\s*"knownRed": "[^"]*",', f"\n   {records}" if records else "", block)
        assert found == 1, name
        return lifted
    case(name, lift)

replace(law, '        let edits = usize::try_from(case["edits"].as_u64().unwrap()).unwrap();\n', '        let edits = usize::try_from(case["edits"].as_u64().unwrap()).unwrap();\n        let records = case["records"].as_u64().map_or(edits, |records| usize::try_from(records).unwrap());\n        let covered = edits - rows;\n')
replace(law, 'if omitted + rows != edits && name != "undo-and-redo" {', 'if omitted + rows != records && name != "undo-and-redo" {')
texts[law], calls = re.subn(r"(differences\.extend\(assert_alike\(name, [^;]*?), (?:omitted|after_window\.omitted)\)\);", r"\1, covered));", texts[law])
assert calls == 4, calls
replace(law, 'let mut whole = opened(&files.pack, &without_head(&spr).await, actor).await;\n                assert_eq!(whole.snapshot_ref().n, Some(value)', 'let mut whole = opened(&files.pack, &without_head(&spr).await, actor.clone()).await;\n                assert_eq!(whole.snapshot_ref().n, Some(value)')
replace(law, '            eprintln!("known red: {name}: {reason}");\n', '''            if case["damage"].as_str().is_some() {
                let reopened = semio_os_store_codec_factory::lifted_store::store_from_pair::<DemoSnapshot, DemoMutation>(&files.pack, &spr, actor.clone(), || Ok(fixture_demo_owners()), None, &mut |_| std::ops::ControlFlow::Continue(())).await;
                if let Ok(store) = reopened {
                    drop(ArtifactStore(store, Some(close_test_store::<DemoSnapshot, DemoMutation>)));
                    differences.push(format!("{name}: the damaged pair opens"));
                }
            }
            eprintln!("known red: {name}: {reason}");
''')
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
