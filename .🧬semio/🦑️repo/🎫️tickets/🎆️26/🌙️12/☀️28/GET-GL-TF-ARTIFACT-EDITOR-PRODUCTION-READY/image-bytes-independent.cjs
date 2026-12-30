const assert=require("node:assert/strict"),fs=require("node:fs"),_=require(process.cwd()+"/node_modules/lodash");
const law=JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-bytes.json"));
for(const length of law.lengths){const source=Buffer.from(_.range(length).map(i=>i*law.multiplier%law.modulus));const copied=Buffer.concat(_.chunk([...source],4096).map(chunk=>Buffer.from(chunk)));assert.deepEqual(copied,source)}console.log(`Lodash chunk oracle confirmed ${law.lengths.length} cases`);
