const assert=require("node:assert/strict"),fs=require("node:fs"),_=require(process.cwd()+"/node_modules/lodash");
const law=JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-proof.json"));
for(const c of law.cases)assert.equal(_.every([c.state==="compatible",c.sameOwner,c.open]),c.allowed);console.log(`Lodash proof oracle confirmed ${law.cases.length} cases`);
