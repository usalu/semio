import { readFileSync } from "node:fs";
const checks = [
  [
    "PDF picker effect",
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🎬️actions/🦀️.rs",
    "\"compare-pick\" => Ok(semio_plugin::Emit { effects: vec![pick_source_effect(\"compare-document\", 1, \"\")], ..Default::default() }),"
  ],
  [
    "host direct actor admission",
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts",
    "const result = await core.dispatchDirectBrowserActorCommand(actor, invocation, viewState, effectOwner.inputSeq);"
  ],
  [
    "command serialization",
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖱️object-edits/🦀️.rs",
    "PdfPageEdit { action: action.to_string(), payload: json!({ \"page\": page, \"object\": object, \"text\": text, \"extra\": extra, \"x\": x, \"y\": y, \"width\": width, \"height\": height, \"red\": red, \"green\": green, \"blue\": blue }).to_string() }"
  ],
  [
    "report effect",
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🆚️compare/🦀️.rs",
    "let args = json!({ \"text\": report.encode(), \"windowId\": WINDOW_KIND_ID, \"windowKindId\": WINDOW_KIND_ID });"
  ],
  [
    "final report apply",
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🦀️.rs",
    "ViewIntent::ShowComparison(text) => next.comparison = CompareReport::decode(text).map(|report| report.encode()).unwrap_or_default(),"
  ]
];
for (const [label, path, anchor] of checks) {
  const text = readFileSync(path, "utf8");
  const count = text.split(anchor).length - 1;
  if (count !== 1) throw Error(label + ": expected one anchor, found " + count);
  console.log(label + ": one anchor");
}
