import json
import difflib
import runpy

m = runpy.run_path("✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py")
p = m["trace_dir"]("din16798")
with open(p + "/🔣️.json", encoding="utf-8") as f:
    doc = json.load(f)
problems = m["verify"]("din16798", doc)
with open(p + "/🦀️.rs", encoding="utf-8") as f:
    current = f.read()
    expected = m["render_rust"](doc)
    if current != expected:
        print("".join(difflib.unified_diff(current.splitlines(keepends=True), expected.splitlines(keepends=True))))
        problems.append("Rust twin is stale")
print("din16798", len(doc["items"]), "ok" if not problems else problems)
raise SystemExit(bool(problems))
