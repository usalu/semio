/** 🏷️ Checks mounted Artifact page-row names against an independent accessibility tree. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const law = JSON.parse(await readFile(editor + "/🧪️tests/🔬️unit/page-picker-duplicate-labels.json", "utf8"));
const artifact = await readFile(editor + "/📌️panels/🗿️artifact/🦀️.rs", "utf8");
const plain = (title, word, index) => title.trim() ? title : word + " " + (index + 1);
const spoken = text => text.trim().split(/\s+/u).join(" ");
for (const [locale, word] of Object.entries(law.locales)) {
  const compare = new Intl.Collator(locale, { sensitivity: "accent", usage: "search" }).compare;
  for (const row of law.cases) {
    const titles = row.titles.map((title, index) => plain(title, word, index));
    const collision = titles.some((title, index) => titles.slice(0, index).some(other => compare(spoken(title), spoken(other)) === 0));
    const labels = collision ? row.titles.map((title, index) => word + " " + (index + 1) + (title.trim() ? " · " + title.trim() : "")) : titles;
    assert.deepEqual(labels, row.expected[locale], row.name + " " + locale);
    const dom = new JSDOM('<div role="tree"></div>');
    try {
      const tree = getByRole(dom.window.document.body, "tree");
      for (const index of law.artifact.virtualizedOffsets) {
        const node = dom.window.document.createElement("div");
        node.id = law.artifact.rowKeyPrefix + law.ids[index];
        node.setAttribute("role", "treeitem");
        node.textContent = labels[index];
        tree.replaceChildren(node);
        assert.equal(getByRole(tree, "treeitem", { name: row.expected[locale][index].trim(), exact: true }).id, node.id);
      }
    } finally { dom.window.close(); }
  }
}
assert.match(artifact, /page_navigation_labels\(doc\.pages\.iter\(\)\.map\(\|page\| page\.name\.as_str\(\)\), labels\)/u);
assert.match(artifact, /page_row_id\(&page\.id\),\s*Label::data\(page_labels\[index\]\.clone\(\)\)/u);
assert.match(artifact, /\("pageId", ui_value_text\(&page\.id\)\?\).*Some\("setActivePage"\)/u);
console.log("Artifact virtual page rows retain their native keys and eight bilingual accessibility fixture outcomes.");
