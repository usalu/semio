const assert = require("node:assert/strict");
const fs = require("node:fs");
const _ = require(process.cwd() + "/node_modules/lodash");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-compatibility.json"));
for (const test of fixture.cases) {
 const incompatible = _.some(test.textures, texture => {
  if (test.webp) return texture.source === test.image;
  const source = _.get(texture, ["extensions","EXT_texture_webp","source"]);
  return _.isNumber(source) && Number.isInteger(source) && source >= 0 && source <= 0xffffffff && source === test.image;
 });
 assert.equal(!incompatible,test.compatible,test.name);
}
console.log(`Lodash compatibility oracle confirmed ${fixture.cases.length} cases`);
