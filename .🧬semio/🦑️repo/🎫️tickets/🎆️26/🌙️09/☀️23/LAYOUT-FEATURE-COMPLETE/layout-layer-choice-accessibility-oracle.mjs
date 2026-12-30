/** 🏷️ Checks inspectable destination names and identity against the live label and owner paths. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { getByRole, getAllByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const root = join(process.cwd(), "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const read = file => readFile(join(root, file), "utf8");
const [law, inspector, local, inherited, renderer, terminology] = await Promise.all([
  read("📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/layer-choice.json").then(JSON.parse),
  read("📌️panels/🔍️inspection/🦀️.rs"),
  read("🎮️commands/🩹️patch-frame/🦀️.rs"),
  read("🎮️commands/🩹️patch-frame/📖️parent/🦀️.rs"),
  readFile(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx"), "utf8"),
  read("🗣️terminology/🦀️.rs"),
]);

assert.match(inspector, /document\.pages\.iter\(\)\.find\(\|page\| page\.id == page_id\).*?&page\.layers/u);
assert.match(inspector, /"parent\.layerId"[^\n]*?parent\.layers\.iter\(\)/u);
assert.match(inspector, /matches!\(field, "layerId" \| "parent\.layerId"\)/u);
assert.match(inspector, /choice_arguments\(field, Some\(value\), frame_id, page_id\)/u);
assert.match(local, /"layerId" => \{\n\s*if page\.layers\.iter\(\)\.all\(\|layer\| layer\.id != payload\.value\)/u);
assert.match(inherited, /if field == "layerId" \{\n\s*if parent\.layers\.iter\(\)\.all\(\|layer\| layer\.id != value\)/u);
assert.match(renderer, /label: props\.label,/u);
assert.match(renderer, /else dispatchTrigger\(context, record, "activate"\)/u);

assert.match(inspector, /UiText::clipped\(&crate::terminology::numbered_layer_name/u);
const labelSource = terminology.match(/fn numbered_layer_name\([^\n]*\{\n([\s\S]*?)\n\}/u)?.[1];
assert.ok(labelSource?.includes("let name = name.trim();"));
assert.ok(labelSource.includes("let number = index + 1;"));
const templates = Array.from(labelSource.matchAll(/format!\("([^"]+)"\)/gu), match => match[1]);
assert.equal(templates.length, 2);
const label = (word, index, input) => {
  const name = input.trim();
  const data = { word, number: index + 1, name };
  return templates[name === "" || name === word ? 0 : 1].replace(/\{(word|number|name)\}/gu, (_, key) => data[key]);
};
for (const [language, word] of [["en", "Layer"], ["de", "Ebene"]]) {
  for (const field of law.fields) {
    for (const offset of [0, law.virtualOffset]) {
      const { window } = new JSDOM('<div role="tree"></div>');
      const tree = getByRole(window.document.body, "tree");
      for (const [index, layer] of law.layers.entries()) {
        if (index < offset) continue;
        const row = window.document.createElement("div");
        row.setAttribute("role", "treeitem");
        row.setAttribute("aria-selected", String(layer.id === law.current));
        row.tabIndex = 0;
        row.dataset.destination = layer.id;
        row.dataset.field = field;
        row.textContent = label(word, index, layer.name);
        tree.append(row);
      }
      assert.equal(getAllByRole(tree, "treeitem").length, law.layers.length - offset);
      for (const [index, expected] of law.expected[language].entries()) {
        if (index < offset) continue;
        const row = getByRole(tree, "treeitem", { name: expected });
        assert.equal(row.dataset.destination, law.layers[index].id);
        assert.equal(row.dataset.field, field);
        assert.equal(row.getAttribute("aria-selected"), String(row.dataset.destination === law.current));
        row.focus();
        assert.equal(window.document.activeElement, row);
      }
      window.close();
    }
  }
}
console.log("Testing Library resolved unique accessible names, exact destination IDs and focus in eight EN/DE owner/window cases.");
