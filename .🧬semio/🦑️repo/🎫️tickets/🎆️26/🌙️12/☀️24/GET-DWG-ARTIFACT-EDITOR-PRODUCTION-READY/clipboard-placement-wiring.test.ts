import { expect, test } from "bun:test";

const declaration = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration";
const stdio = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";
const sheets = `${stdio}/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets`;
const placementOwners = [
  `${declaration}/🪟️surface/✏️artifact-editor-trait/🦀️.rs`,
  `${stdio}/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs`,
  ...["🧱️base", "🔒️strict", "🌉️transitional"].map(subset => `${sheets}/${subset}/✏️editor/🦀️.rs`),
  "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs",
];
const falliblePlacement = /\bfn paste_placement\([^)]*\)\s*->\s*Result\s*<\s*(?:\w+::)*PastePlacement\s*,\s*(?:\w+::)*ClipboardError\s*>/u;

test("clipboard placement implementations agree on the fallible surface contract", async () => {
  const sources = await Promise.all(placementOwners.map(path => Bun.file(path).text()));
  for (const [index, path] of placementOwners.entries()) expect(sources[index], path).toMatch(falliblePlacement);

  const dispatch = await Bun.file(`${declaration}/📋️clipboard/🦀️.rs`).text();
  expect(dispatch).toMatch(/E::paste_placement\([^)]*\)\.map_err\(paste_refusal\)\?\s*;\s*E::paste_emit_into\(/u);
});
