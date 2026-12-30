"""🗂️ Enters the DIN V 18599 own comparison values in the NDP registry and links their table crate, all files in one go.

`python3 -B -I <this file> [--write]` from the repository root. Without `--write` it only lists the files it would change. It reads every file fresh, refuses a registry whose tables differ from the generator, and refuses to write while a norm build runs, because such a build does not know the new crate.
"""

import importlib.util, json, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
NORM = pathlib.Path("✏️s/🔌️plugins/📕️norm")
NDP = NORM / "⚖️compliance/📜️annex-and-tables/🔖️ndp"
ANY = NORM / "🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any"
CHECKS = ANY / "🧬️schema/💡️inferences/⚖️checks/🩺️document-evaluation/💡️lighting-water-cooling-checks/🦀️.rs"
TESTS = ANY / "🧬️schema/🧪️tests/⚖️compliance/🦀️.rs"
NEXT = "semio-s-plugin-norm-ndp-din4108"


def replaced(text, old, new, path):
    assert text.count(old) == 1, f"{path}: {text.count(old)} times {old[:80]!r}"
    return text.replace(old, new)


def before(text, anchor, path):
    return replaced(text, anchor, anchor.replace("din4108", "din18599") + anchor, path)


def generator():
    spec = importlib.util.spec_from_file_location("ndp_codegen", NDP / "🏭️codegen/🐍️.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def planned():
    files, rows = {}, json.loads((HERE / "din18599-registry-rows-2026-12-22.json").read_text(encoding="utf-8"))
    registry, codegen, table = NDP / "🔣️.json", NDP / "🏭️codegen/🔣️.json", NDP / "🗃️table.rs"
    original = registry.read_text(encoding="utf-8")
    entries = json.loads(original)["entries"]
    dump = lambda items: json.dumps({"entries": items}, ensure_ascii=False, indent=1) + "\n"
    assert dump(entries) == original, "the registry is not in its canonical form"
    assert not {e["id"] for e in entries} & {e["id"] for e in rows["entries"]}, "the rows are already entered"
    tool = generator()
    drift = [p for p, text in tool.plan(entries, table).items() if not p.exists() or p.read_text(encoding="utf-8") != text]
    assert not drift, f"tables differ from the generator: {drift}"
    entries = sorted(entries + rows["entries"], key=lambda e: e["id"])
    files[registry] = dump(entries)
    line = '    "din16798": ["EN 16798-1"],\n'
    files[codegen] = replaced(codegen.read_text(encoding="utf-8"), line, line + '    "din18599": ["DIN V 18599"],\n', codegen)
    tool.TABLES = json.loads(files[codegen])["tables"]
    tables = {p: text for p, text in tool.plan(entries, table).items() if not p.exists() or p.read_text(encoding="utf-8") != text}
    assert {p for p in tables if "din18599" not in str(p)} == {table}, "a table of another norm would change"
    files |= tables
    for path, anchor in (
        (NDP / "📦️packages/🦀️rust/Cargo.toml", f'{NEXT} = {{ path = "../../🗃️table/din4108/📦️packages/🦀️rust" }}\n'),
        (NORM / "Cargo.toml", '    "⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/din4108/📦️packages/🦀️rust",\n'),
    ):
        files[path] = before(path.read_text(encoding="utf-8"), anchor, path)
    owners = pathlib.Path("📋️build-owners.json")
    text = owners.read_text(encoding="utf-8")
    start = text.rindex("    {\n", 0, text.index(f'"name": "{NEXT}"'))
    files[owners] = before(text, text[start : text.index("    },\n", start) + len("    },\n")], owners)
    for path in [pathlib.Path("✏️s/Cargo.lock"), pathlib.Path("🌎️hub/Cargo.lock"), pathlib.Path("✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"), NORM / "Cargo.lock", NORM / "🏭️bridge/Cargo.lock", *sorted((NORM / "🗿️artifacts").glob("*/Cargo.lock"))]:
        text = before(path.read_text(encoding="utf-8"), f' "{NEXT}",\n', path)
        start = text.index(f'[[package]]\nname = "{NEXT}"\n')
        files[path] = before(text, text[start : text.index("\n\n", start) + 2], path)
    text = CHECKS.read_text(encoding="utf-8")
    for old, new in (
        ("report.push(check.annex(annex).explanation(copy(\n                &format!(\"Zone {} LPD", "let cited = match zone.usage_profile {\n                UsageProfile::WFH => \"ndp.din18599.comparison.lighting.wfh\",\n                UsageProfile::Office => \"ndp.din18599.comparison.lighting.office\",\n                UsageProfile::School => \"ndp.din18599.comparison.lighting.school\",\n            };\n            report.push(check.annex(annex).ndp(cited).explanation(copy(\n                &format!(\"Zone {} LPD"),
        ("report.push(check.annex(annex).explanation(copy(\n            &format!(\"η_sys", "report.push(check.annex(annex).ndp(\"ndp.din18599.comparison.heating-efficiency\").explanation(copy(\n            &format!(\"η_sys"),
        ("energy(q_w), energy(comparison)).annex(annex)", "energy(q_w), energy(comparison)).annex(annex).ndps(&[\n            \"ndp.din18599.comparison.dhw.storage\",\n            \"ndp.din18599.comparison.dhw.storage-floor\",\n            \"ndp.din18599.comparison.dhw.distribution\",\n            \"ndp.din18599.comparison.dhw.distribution-floor\",\n        ])"),
        ("energy(q_c), energy(comparison)).annex(annex)", "energy(q_c), energy(comparison)).annex(annex).ndp(\"ndp.din18599.comparison.cooling-to-heating\")"),
    ):
        text = replaced(text, old, new, CHECKS)
    files[CHECKS] = text
    text = TESTS.read_text(encoding="utf-8")
    ids = {"RESIDENTIAL": "lighting.wfh", "OFFICE": "lighting.office", "SCHOOL": "lighting.school", "OWN_HEATING_SYSTEM_EFFICIENCY": "heating-efficiency", "OWN_COOLING_TO_HEATING_RATIO": "cooling-to-heating", "STORAGE_OF_USEFUL": "dhw.storage", "DISTRIBUTION_OF_USEFUL": "dhw.distribution", "STORAGE_FLOOR_KWH_A": "dhw.storage-floor", "DISTRIBUTION_FLOOR_KWH_A": "dhw.distribution-floor"}
    at = text.index("fn own_comparison_values_inform_and_never_decide")
    head, tail = text[:at], text[at:]
    for line in tail[: tail.index("    ] {\n")].splitlines(keepends=True):
        name = next((n for n in ids if line.startswith("        (") and (f"::{n}, &" in line or line.startswith(f"        ({n}, &"))), None)
        if name:
            tail = replaced(tail, line, line.replace("),\n", f', "ndp.din18599.comparison.{ids.pop(name)}"),\n'), TESTS)
    assert not ids, ids
    tail = tail.replace("for (constant, expected) in [", "for (constant, expected, id) in [", 1)
    tail = replaced(tail, "        assert_eq!(constant, expected.as_f64().unwrap());\n", "        assert_eq!(constant, expected.as_f64().unwrap());\n        assert_eq!(semio_s_plugin_norm_compliance::ndp(id).map(|entry| entry.recommended), Some(semio_s_plugin_norm_compliance::NdpValue::Number(constant)), \"{id}\");\n", TESTS)
    files[TESTS] = head + tail
    return files


def running():
    pids = subprocess.run(["pgrep", "-x", "cargo"], capture_output=True, text=True).stdout.split()
    folders = [subprocess.run(["lsof", "-a", "-d", "cwd", "-p", pid, "-Fn"], capture_output=True, text=True).stdout for pid in pids]
    return [pid for pid, folder in zip(pids, folders) if "semio" in folder]


if __name__ == "__main__":
    files = planned()
    for path in files:
        print("new " if not path.exists() else "edit", path)
    if "--write" in sys.argv:
        if running():
            sys.exit(f"builds are running: {running()}; nothing written")
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print("written", len(files))
