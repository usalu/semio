from pathlib import Path
import json, re, sys

root = Path(__file__).resolve().parents[7]
source = root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs"
fixture = root / "✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🔣️.json"
text = source.read_text()
body = text[text.index("fn finish_child("):text.index("fn color_of(", text.index("fn finish_child("))]
match = re.search(r"if (.+?) \{\n\s*let payload = self\.last_payload\.take\(\)", body)
assert match
expr = match.group(1).replace("self.publication", "publication")
if "--prior" in sys.argv:
    expr = "!contradiction && " + expr
cases = json.loads(fixture.read_text())["cases"]
tests = "\n".join(f"assert_eq!(gate({str(c['admitted']).lower()},{str(c['contradiction']).lower()},{str(c['cancelled']).lower()}),{str(c['publishPreview']).lower()},\"{c['id']}\");" for c in cases)
out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
(out / "bitmap-publication-gate.rs").write_text("struct Publication { fault: bool }\nimpl Publication { fn is_fault(&self)->bool { self.fault } }\nfn gate(admitted:bool, contradiction:bool, cancelled:bool)->bool { if cancelled {return false} let publication=Some(Publication{fault:!admitted}); " + expr + " }\nfn main(){\n" + tests + "\nprintln!(\"source-backed gate passed\");}\n")
