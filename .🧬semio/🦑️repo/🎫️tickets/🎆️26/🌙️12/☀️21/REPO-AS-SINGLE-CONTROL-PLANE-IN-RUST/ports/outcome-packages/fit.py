"""📐️ Fits two steps of other turns to today's tree, inside one copy only: python3 -I fit.py <copy>  (their owners have to cut them again)"""
import json, pathlib, sys

copy = pathlib.Path(sys.argv[1]).resolve()
if (copy / ".git").exists():
    sys.exit("this is a repository, not a copy")
ports = copy / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports"
core = ports / "command-contract/core.json"
group = json.loads(core.read_text(encoding="utf8"))
kept = [edit for edit in group["edits"] if not (edit["file"].endswith("🚪️entrypoint/🦀️.rs") and edit["old"] == "        std::process::exit(0);\n")]
assert len(kept) == len(group["edits"]) - 1
core.write_text(json.dumps({**group, "edits": kept}, ensure_ascii=False, indent=1), encoding="utf8")
claims = ports / "dashboard-views/claims.py"
text = claims.read_text(encoding="utf8")
old = "fn claims(root: &Path, language: &str, problems: &mut Vec<String>)"
assert text.count(old) == 2
text = text.replace(old, "fn claims(journals: &Journals, language: &str, problems: &mut Vec<String>)")
claims.write_text(text, encoding="utf8")
