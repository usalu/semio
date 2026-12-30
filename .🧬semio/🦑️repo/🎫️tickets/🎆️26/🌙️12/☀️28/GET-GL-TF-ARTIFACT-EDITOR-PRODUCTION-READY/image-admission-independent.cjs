const assert = require("node:assert/strict");
const fs = require("node:fs");
const sharp = require(process.cwd() + "/node_modules/sharp");
const fixture = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-admission.json"));
(async () => {
  for (const format of ["png", "jpeg", "webp"]) {
    const image = await sharp({create:{width:1,height:1,channels:3,background:{r:1,g:2,b:3}}})[format]().toBuffer();
    assert.equal((await sharp(image).metadata()).format, format);
    const sample = Buffer.from(fixture.cases.find(c => c.name === format).bytes);
    if (format === "webp") { assert.deepEqual(image.subarray(0,4), sample.subarray(0,4)); assert.deepEqual(image.subarray(8,12), sample.subarray(8,12)); }
    else assert.deepEqual(image.subarray(0,sample.length), sample);
  }
  console.log("Sharp independently confirmed PNG, JPEG and WebP fixture signatures");
})().catch(error => { console.error(error); process.exitCode = 1; });
