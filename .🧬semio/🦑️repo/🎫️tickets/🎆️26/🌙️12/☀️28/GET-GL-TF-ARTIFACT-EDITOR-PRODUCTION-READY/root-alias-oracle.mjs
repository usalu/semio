import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {parse} from "jsonc-parser";
const input=await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-root-alias.json","utf8");
const fixture=JSON.parse(input);assert.deepEqual(parse(input),fixture);
const selected=fixture.indices.reduce((node,index)=>node[index],fixture.root);
assert.equal(selected,fixture.selected);assert.notEqual(selected,fixture.replacement);
console.log("JSON.parse and jsonc-parser agree on the selected descendant and distinct replacement.");
