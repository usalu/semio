"""🧱️ Law: a list whose result does not parse is refused whole and the tree stays as it was. Run: python3 -I -B law.py"""
import importlib.util, json, os, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("applier", os.path.join(HERE, "..", "apply-after-picture.py"))
applier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(applier)
joint = applier.plans(os.path.abspath(os.path.join(HERE, *[".."] * 8)))
applier.plans = lambda root: joint

CASES = [
    ("key.ts", "void run(() => wait({ a: 1 }));\n", "{ a: 1 }));", "{ a: 1 })), true));", "esbuild"),
    ("data.json", '{"a": 1}\n', "1}", "1,}", "strict JSON"),
    ("unit.rs", "fn a() -> u8 { (1) }\n", "(1)", "(1", "parse"),
]
failed = []
for name, before, find, replace, parser in CASES:
    work = tempfile.mkdtemp()
    os.makedirs(os.path.join(work, "lists", "🧾️edits"))
    for rel, body in ((name, before), ("fine.ts", "export const one = 1;\n")):
        with open(os.path.join(work, rel), "w", encoding="utf-8") as handle:
            handle.write(body)
    edits = [{"id": "1", "file": "fine.ts", "find": "= 1;", "replace": "= 2;"}, {"id": "2", "file": name, "find": find, "replace": replace}]
    with open(os.path.join(work, "lists", "🧾️edits", "broken.json"), "w", encoding="utf-8") as handle:
        json.dump({"edits": edits}, handle)
    real = applier.HERE
    staged_faults = []
    applier.HERE = os.path.join(work, "lists")
    staged = applier.stage(joint, work, ["broken"], {})
    applier.HERE = real
    faults = staged.faults or applier.unparsable(staged)
    applier.GROUPS, gate = [("law", ["broken"])], applier.stage
    applier.stage = lambda module, root, names, below: staged
    sys.argv = ["apply", "--apply", "--root", work, "--group", "law"]
    status = applier.main()
    applier.stage = gate
    kept = [open(os.path.join(work, rel), encoding="utf-8").read() for rel in (name, "fine.ts")]
    if not (status == 1 and faults and parser in faults[0][0] and kept == [before, "export const one = 1;\n"]):
        failed.append((name, status, faults, kept))
    shutil.rmtree(work)
print("FAILED" if failed else f"ok: {len(CASES)} broken lists refused, their trees unchanged", failed or "")
sys.exit(1 if failed else 0)
