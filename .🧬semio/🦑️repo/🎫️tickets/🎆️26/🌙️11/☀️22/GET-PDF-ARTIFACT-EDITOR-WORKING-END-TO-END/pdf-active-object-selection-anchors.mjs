import fs from "node:fs";
import { spawnSync } from "node:child_process";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/";
const edits = [
  ["🪟️windows/🦀️.rs", [
    [
      "    let page_index = selected.and_then(|id| paper_page_index(snapshot, id));\n    let object = selected.filter(|_| page_index.is_none()).and_then(|ids| find_object(snapshot, ids.split(',').next().unwrap_or(ids))).map(|mut object| {",
      "    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));\n" +
      "    let object = selected.and_then(|ids| ids.split(',').find(|id| object_page_index(id) == Some(page_index) && paper_page_index(snapshot, id).is_none()))\n" +
      "        .and_then(|id| find_object(snapshot, id)).map(|mut object| {",
    ],
    ["    });\n    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));\n    let heading", "    });\n    let heading"],
  ]],
  ["🖐️manipulation/🦀️.rs", [
    [
      '        let collapse = (held && ids.len() > group.len()).then_some(hit);\n        return Manipulation { effects, gesture: opened(Gesture { collapse, ..Gesture::new(GestureKind::Move, sheet, pointer, ids) }), ..Default::default() };',
      '        let focus_page = (!extend).then(|| object_page_index(&hit)).flatten();\n' +
      '        let collapse = (held && ids.len() > group.len()).then_some(hit);\n' +
      '        return Manipulation { effects, focus_page, gesture: opened(Gesture { collapse, ..Gesture::new(GestureKind::Move, sheet, pointer, ids) }), ..Default::default() };',
    ],
  ]],
  ["🧪️tests/🔬️unit/🦀️.rs", [
    [
      '    for (current_page, selection) in [(1, Some("p0:paper")), (1, None), (99, None)] {',
      '    let prior_object = objects(&snapshot).into_iter().find(|object| object.page == 0).expect("first-page object");\n' +
      '    for (current_page, selection) in [(1, Some("p0:paper")), (1, Some(prior_object.id.as_str())), (1, None), (99, None)] {',
    ],
  ]],
];
const next = [];
for (const [file, replacements] of edits) {
  const path = editor + file;
  let source = fs.readFileSync(path, "utf8");
  for (const [before, after] of replacements) {
    if (source.split(before).length !== 2) throw Error("Page inspector selection anchor mismatch: " + file);
    source = source.replace(before, () => after);
  }
  const parsed = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "navigation", "--edition=2024", "-Zparse-crate-root-only=yes", "-"], { input: source, encoding: "utf8" });
  if (parsed.status !== 0) throw Error(file + "\n" + (parsed.stderr || parsed.error));
  next.push([path, source]);
}
if (process.argv.includes("--apply")) for (const [file, source] of next) fs.writeFileSync(file, source);
console.log(JSON.stringify({ parsed: next.length, applied: process.argv.includes("--apply") }));
