const assert = require("node:assert/strict");
const fs = require("node:fs");
const _ = require(process.cwd() + "/node_modules/lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-target.json"));
const slots = ["baseColor","metallicRoughness","normal","occlusion","emissive","clearcoat","clearcoatRoughness","clearcoatNormal","sheenColor","sheenRoughness","specular","specularColor","transmission","thickness","iridescence","iridescenceThickness","anisotropy"];
for (const test of fixture.cases) {
 let result, index, slotIndex;
 if (test.id === undefined) result = "missing-target";
 else { const match = /^(image|material)-([+]?[0-9]+)$/.exec(test.id);
  if (!match) result = "invalid-material";
  else { index = _.toNumber(match[2]); if (match[1] === "image") result = index < test.images ? "replace" : "invalid-image";
   else if (index >= test.materials) result = "invalid-material";
   else { slotIndex = _.findIndex(slots, slot => slot === (test.slot ?? "baseColor")); result = slotIndex < 0 ? "invalid-slot" : slotIndex < 5 ? "core" : "extension"; }
  }
 }
 assert.equal(result,test.result); if (test.index !== undefined) assert.equal(index,test.index); if (test.slotIndex !== undefined) assert.equal(slotIndex,test.slotIndex);
}
console.log(`Lodash target oracle confirmed ${fixture.cases.length} cases`);
