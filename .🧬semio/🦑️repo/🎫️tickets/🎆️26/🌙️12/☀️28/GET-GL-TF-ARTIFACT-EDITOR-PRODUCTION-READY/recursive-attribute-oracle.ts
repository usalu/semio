import assert from "node:assert/strict";
import { parse } from "jsonc-parser";
const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🔢️attribute-map-and-defaults/🧪️tests/recursive-retirement.json";
const errors: any[] = []; const fixture = parse(await Bun.file(path).text(), errors); assert.deepEqual(errors, []);
const nodes = (value: any): number => Array.isArray(value) ? 1 + value.reduce((sum: number, entry: any) => sum + nodes(entry), 0) : 1;
assert.equal(nodes(fixture.tree), fixture.treeNodes); assert.ok(fixture.deepNesting > 64);
assert.equal(fixture.tree[3][0].POSITION, 7); assert.equal(fixture.tree[4].NORMAL, 12);
console.log("jsonc-parser verified recursive attribute fixture and retirement-depth case");
