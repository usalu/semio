const assert = require("node:assert/strict");
const fs = require("node:fs");
const Ajv = require("ajv");
const {Database} = require("bun:sqlite");
const {cases} = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const paths = {type:"array", items:{type:"string"}};
const bound = {type:"integer", minimum:1};
const schema = {
 type:"array",
 items:{
  type:"object", additionalProperties:false, required:["name","limits","groups","present","batches","changed"],
  properties:{
   name:{type:"string"},
   limits:{type:"object", additionalProperties:false, required:["trees","rows","bytes"], properties:{trees:bound,rows:bound,bytes:bound}},
   groups:{type:"array",items:paths},
   present:paths,
   batches:{anyOf:[{type:"array",items:bound},{type:"null"}]},
   changed:paths,
  },
 },
};
const ajv = new Ajv({strict:true});
assert(ajv.validate(schema,cases),ajv.errorsText(ajv.errors));
const db = new Database(":memory:");
const changed = db.query("SELECT DISTINCT p.value AS path FROM json_each(?1) AS g JOIN json_each(g.value) AS p WHERE p.value IN (SELECT value FROM json_each(?2)) ORDER BY path");
const wire = trees => Buffer.byteLength(JSON.stringify({trees:trees.map(absent=>({files:[],directories:[],listings:[],absent})),stampedFiles:[]}),"utf8");
const inside = (groups,bounds) =>
 groups.length <= bounds.trees && groups.flat().length <= bounds.rows && wire(groups) <= bounds.bytes;
for (const row of cases) {
 let batches = [];
 if (row.groups.some(group => !inside([group],row.limits))) batches = null;
 else for (let at=0; at<row.groups.length;) {
  let end=at+1;
  while (end<row.groups.length && inside(row.groups.slice(at,end+1),row.limits)) end++;
  batches.push(end-at);
  at=end;
 }
 assert.deepEqual(batches,row.batches,row.name);
 const union = batches === null ? [] : changed.all(JSON.stringify(row.groups),JSON.stringify(row.present)).map(row=>row.path);
 assert.deepEqual(union,row.changed,row.name);
}
db.close();
console.log(cases.length + " drift batch cases matched the independent byte and SQLite union oracle.");
