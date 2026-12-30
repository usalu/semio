import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parseTree } from "jsonc-parser";

const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const read = async path => JSON.parse(await readFile(new URL(path, tender), "utf8"));
const { layout } = await import(new URL("formats/pages.ts", tender));
const { document } = await read("🧪️tests/cases.json");
const { cases } = await read("🧪️tests/native-layout-members.json");
const clean = JSON.stringify(layout(document, false));

function uniqueMembers(tree) {
  const pending = [tree];
  while (pending.length > 0) {
    const node = pending.pop();
    const children = node.children ?? [];
    if (node.type === "object") {
      const keys = children.map(property => property.children[0].value);
      if (new Set(keys).size !== keys.length) return false;
    }
    pending.push(...children);
  }
  return true;
}

for (const { target, prefix, accept } of cases) {
  const member = `${JSON.stringify(target)}:`;
  assert.ok(clean.includes(member));
  const errors = [];
  const tree = parseTree(clean.replace(member, prefix + member), errors, { disallowComments: true });
  assert.deepEqual(errors, [], target);
  assert.ok(tree);
  assert.equal(uniqueMembers(tree), accept, prefix + member);
}
console.log("Layout's neutral member cases match the independent JSON syntax tree");
