"""📤️ "Export Drawing" of a revision no preview evaluation has proven is refused by name in English and German instead of waiting without end: drawing-export-unevaluated.py <tree>... (release27 line of the export; refuses a tree that lacks an anchor)."""
import json, sys
D = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/"
EN, DE = "the drawing has not been evaluated in this version yet; wait for the preview, then export again", "die Zeichnung ist in diesem Stand noch nicht ausgewertet; bitte die Vorschau abwarten und erneut exportieren"
def transform(tree):
    out = {}
    def sub(path, old, new, count=1):
        text = out[path] if path in out else open(f"{tree}/{path}", encoding="utf-8").read()
        assert text.count(old) == count, (tree, path[len(D):], text.count(old), old)
        out[path] = text.replace(old, new)
    steps, fixture, schema, test = D + "👣️steps/🦀️.rs", D + "👣️steps/🧪️tests/🔣️.json", D + "👣️steps/🧪️tests/🧬️.json", D + "👣️steps/🧪️tests/🦀️.rs"
    sub(fixture, '  "refusals": {\n', '  "refusals": {\n    "unevaluated": {\n      "en": ' + json.dumps(EN) + ',\n      "de": ' + json.dumps(DE, ensure_ascii=False) + '\n    },\n')
    text = open(f"{tree}/{schema}", encoding="utf-8").read()
    parsed = json.loads(text)
    rows = parsed["properties"]["refusals"]
    assert "unevaluated" not in rows["properties"], (tree, "already applied")
    rows["required"].append("unevaluated")
    rows["properties"]["unevaluated"] = rows["properties"]["noDrawing"]
    out[schema] = json.dumps(parsed, ensure_ascii=False, indent=2) + "\n"
    sub(test, '    assert_eq!(NO_DRAWING, worded("noDrawing"));\n', '    assert_eq!(NO_DRAWING, worded("noDrawing"));\n    assert_eq!(NOT_EVALUATED, worded("unevaluated"));\n')
    sub(steps, "/// 🫙️ No wire delivers a drawing into an output widget.\n", f'/// ⏳️ No preview evaluation has proven the revision the export reads, so there is nothing to wait for.\npub const NOT_EVALUATED: &str = "{EN} / {DE}";\n/// 🫙️ No wire delivers a drawing into an output widget.\n')
    source, work = D + "📥️source/🦀️.rs", D + "🧵️work/🦀️.rs"
    sub(source, "    Ready(T),\n    Failed,\n}\n", "    Ready(T),\n    Failed,\n    Unevaluated,\n}\n")
    sub(source, "if !owner.export_proof.authorizes(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Pending); }", "if !owner.export_proof.authorizes(operation.generation, operation.canonical_base_revision) { return Ok(EvaluationTurn::Unevaluated); }")
    sub(work, "steps::{ExportSteps, EVALUATION_FAILED}", "steps::{ExportSteps, EVALUATION_FAILED, NOT_EVALUATED}")
    sub(work, "                EvaluationTurn::Failed => Err(refusal(EVALUATION_FAILED)),\n                _ => Ok(self.stage(wires)),\n", "                EvaluationTurn::Failed => Err(refusal(EVALUATION_FAILED)),\n                EvaluationTurn::Unevaluated => Err(refusal(NOT_EVALUATED)),\n                _ => Ok(self.stage(wires)),\n")
    sub(work, "            EvaluationTurn::Ready(Some(file)) => Ok(ExportTurn::Output(file)),\n", "            EvaluationTurn::Unevaluated => Err(refusal(NOT_EVALUATED)),\n            EvaluationTurn::Ready(Some(file)) => Ok(ExportTurn::Output(file)),\n")
    return out
done = {tree: transform(tree) for tree in sys.argv[1:]}
for tree, out in done.items():
    for path, text in out.items(): open(f"{tree}/{path}", "w", encoding="utf-8").write(text)
    print("done", tree, len(out))
