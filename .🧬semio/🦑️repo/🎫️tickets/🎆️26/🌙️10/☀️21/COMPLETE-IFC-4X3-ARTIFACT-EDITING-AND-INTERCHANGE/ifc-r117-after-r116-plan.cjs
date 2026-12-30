/** 🧭 Derives the R116-to-R117 source plan from two authenticated plans. */
const assert = require("node:assert/strict"), fs = require("node:fs"), path = require("node:path"), {createHash} = require("node:crypto");
const root = path.join(__dirname,"🗑️generated"), previous = path.join(root,"ifc-r116-source"), combined = path.join(root,"ifc-r117-source"), output = path.join(root,"ifc-r117-after-r116");
const digest = value => createHash("sha256").update(value).digest("hex");
const load = (directory, pin) => {const bytes=fs.readFileSync(path.join(directory,"plan.json")); assert.equal(digest(bytes),pin); return JSON.parse(bytes);};
const before = load(previous,"fc0927b242de0283f8906c3bb6617002b96823a9a2da610dce6bb55ab394dc9a"), after = load(combined,"bbe06972cddd1f91d02f15e55cb3fa1f2333eebe383335713fcd977b96efe4ac");
for (const row of before) {const match=after.find(value=>value.file===row.file); assert.ok(match); assert.equal(match.from,row.from); if (!row.file.endsWith("/app.ts") && !row.file.endsWith("/extrusion.ts")) assert.equal(match.to,row.to);}
const names=["app.ts","extrusion.ts"];
fs.mkdirSync(output);
const plan=names.map((name,index)=>{
  const row=after.find(value=>value.file.endsWith("/"+name)), n=after.indexOf(row); assert.ok(row);
  const earlier=before.find(value=>value.file===row.file), original=fs.readFileSync(path.join(earlier?previous:combined,(earlier?before.indexOf(earlier):n)+(earlier?".proposed":".original"))), proposed=fs.readFileSync(path.join(combined,n+".proposed"));
  assert.equal(digest(original),earlier?earlier.to:row.from); assert.equal(digest(proposed),row.to);
  fs.writeFileSync(path.join(output,index+".original"),original,{flag:"wx"}); fs.writeFileSync(path.join(output,index+".proposed"),proposed,{flag:"wx"});
  return {file:row.file,from:digest(original),to:row.to,bytes:proposed.length};
});
const bytes=Buffer.from(JSON.stringify(plan,null,2)+"\n"); fs.writeFileSync(path.join(output,"plan.json"),bytes,{flag:"wx"}); console.log(JSON.stringify({directory:output,pin:digest(bytes),files:plan}));
