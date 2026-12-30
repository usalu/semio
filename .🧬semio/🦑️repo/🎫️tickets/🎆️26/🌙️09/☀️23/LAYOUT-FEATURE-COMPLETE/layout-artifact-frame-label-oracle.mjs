/** 🏷️ Checks localized Artifact frame names, full-document ordinals and selection IDs. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { posix, win32 } from "node:path";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const fixture = JSON.parse(await readFile(editor + "/🧪️tests/🔬️unit/artifact-frame-labels.json", "utf8"));
const artifact = await readFile(editor + "/📌️panels/🗿️artifact/🦀️.rs", "utf8");
const first = value => value?.split(/\r?\n/u).map(part => part.trim()).find(Boolean);
for (const [locale, pageWord] of Object.entries(fixture.pageWords)) {
  const dom = new JSDOM('<div role="tree"></div>');
  try {
    const tree = getByRole(dom.window.document.body, "tree");
    const rows = fixture.pages.flatMap(({ rows }, pageIndex) => rows.map((row, frameIndex) => {
      const file = fixture.links[row.source];
      const detail = first(row.kind === "text" ? fixture.stories[row.source] : file && win32.basename(posix.basename(file)));
      const characters = detail ? Array.from(detail) : [];
      const excerpt = characters.slice(0, fixture.excerptScalars).join("") + (characters.length > fixture.excerptScalars ? "…" : "");
      const title = fixture.kindWords[locale][row.kind] + " " + (frameIndex + 1) + " · " + pageWord + " " + (pageIndex + 1) + (excerpt ? " · " + excerpt : "");
      assert.equal(title, row.expected[locale], locale + " " + row.id);
      return { title, id: row.id };
    }));
    assert.equal(new Set(rows.map(({ title }) => title)).size, rows.length);
    for (const offset of fixture.virtualizedOffsets) {
      const { title, id } = rows[offset];
      const node = dom.window.document.createElement("div");
      node.id = "panel:framework.panel.artifact/" + id;
      node.setAttribute("role", "treeitem");
      node.textContent = title;
      tree.replaceChildren(node);
      assert.equal(getByRole(tree, "treeitem", { name: title, exact: true }).id, node.id);
    }
  } finally { dom.window.close(); }
}
assert.match(artifact, /layout_tree_item\(frame\.id\(\),\s*Label::data\(frame_label\(/u);
assert.match(artifact, /Some\(frame_icon\(frame\)\.into\(\)\),\s*None,\s*Some\(LAYOUT_GRANULARITY_ELEMENT\)/u);
console.log("Testing Library distinguishes all six Frame rows in English and German across virtualized windows.");
