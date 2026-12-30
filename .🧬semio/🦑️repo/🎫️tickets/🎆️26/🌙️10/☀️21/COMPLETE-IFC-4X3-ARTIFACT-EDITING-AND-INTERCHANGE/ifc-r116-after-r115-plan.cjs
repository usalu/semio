/** 🧭 Derives the R115-to-R116 source plan from two authenticated plans. */
const assert = require("node:assert/strict"), fs = require("node:fs"), path = require("node:path"), {createHash} = require("node:crypto");
const root = path.join(__dirname,"🗑️generated"), previous = path.join(root,"ifc-r115-source"), combined = path.join(root,"ifc-r116-source"), output = path.join(root,"ifc-r116-after-r115");
const digest = value => createHash("sha256").update(value).digest("hex");
const load = (directory, pin) => {const bytes=fs.readFileSync(path.join(directory,"plan.json")); assert.equal(digest(bytes),pin); return JSON.parse(bytes);};
const before = load(previous,"6600eee98aa98e0b115d5ae5ca941cdd9400b06e9d4581f73884fd552d589db6"), after = load(combined,"fc0927b242de0283f8906c3bb6617002b96823a9a2da610dce6bb55ab394dc9a");
for (const row of before) {const match=after.find(value=>value.file===row.file); assert.ok(match); assert.equal(match.from,row.from); if (!row.file.endsWith("/app.ts") && !row.file.endsWith("/index.html")) assert.equal(match.to,row.to);}
const names=["app.ts","index.html"];
fs.mkdirSync(output);
const plan=names.map((name,index)=>{
  const row=after.find(value=>value.file.endsWith("/"+name)), n=after.indexOf(row); assert.ok(row);
  const earlier=before.find(value=>value.file===row.file), original=fs.readFileSync(path.join(earlier?previous:combined,(earlier?before.indexOf(earlier):n)+(earlier?".proposed":".original"))), proposed=fs.readFileSync(path.join(combined,n+".proposed"));
  assert.equal(digest(original),earlier?earlier.to:row.from); assert.equal(digest(proposed),row.to);
  fs.writeFileSync(path.join(output,index+".original"),original,{flag:"wx"}); fs.writeFileSync(path.join(output,index+".proposed"),proposed,{flag:"wx"});
  return {file:row.file,from:digest(original),to:row.to,bytes:proposed.length};
});
const bytes=Buffer.from(JSON.stringify(plan,null,2)+"\n"); fs.writeFileSync(path.join(output,"plan.json"),bytes,{flag:"wx"}); console.log(JSON.stringify({directory:output,pin:digest(bytes),files:plan}));
