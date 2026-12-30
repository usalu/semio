/** 🧭 Derives the R114-to-R115 source plan from two authenticated plans. */
const assert = require("node:assert/strict"), fs = require("node:fs"), path = require("node:path"), {createHash} = require("node:crypto");
const root = path.join(__dirname,"🗑️generated"), previous = path.join(root,"ifc-beam-section-source"), combined = path.join(root,"ifc-r115-source"), output = path.join(root,"ifc-r115-after-section");
const digest = value => createHash("sha256").update(value).digest("hex");
const load = (directory, pin) => {const bytes=fs.readFileSync(path.join(directory,"plan.json")); assert.equal(digest(bytes),pin); return JSON.parse(bytes);};
const before = load(previous,"bfa624f8a9e5e005844283dcab21202eed07bb8392aaafb8ce28619d21f01c0d"), after = load(combined,"6600eee98aa98e0b115d5ae5ca941cdd9400b06e9d4581f73884fd552d589db6");
for (const row of before) {const match=after.find(value=>value.file===row.file); assert.ok(match); assert.equal(match.from,row.from); if (!row.file.endsWith("/app.ts")) assert.equal(match.to,row.to);}
const names=["app.ts","edition.ts","edition-worker.ts"];
fs.mkdirSync(output);
const plan=names.map((name,index)=>{
  const row=after.find(value=>value.file.endsWith("/"+name)), n=after.indexOf(row); assert.ok(row);
  const earlier=before.find(value=>value.file===row.file), original=fs.readFileSync(path.join(earlier?previous:combined,(earlier?before.indexOf(earlier):n)+(earlier?".proposed":".original"))), proposed=fs.readFileSync(path.join(combined,n+".proposed"));
  assert.equal(digest(original),earlier?earlier.to:row.from); assert.equal(digest(proposed),row.to);
  fs.writeFileSync(path.join(output,index+".original"),original,{flag:"wx"}); fs.writeFileSync(path.join(output,index+".proposed"),proposed,{flag:"wx"});
  return {file:row.file,from:digest(original),to:row.to,bytes:proposed.length};
});
const bytes=Buffer.from(JSON.stringify(plan,null,2)+"\n"); fs.writeFileSync(path.join(output,"plan.json"),bytes,{flag:"wx"}); console.log(JSON.stringify({directory:output,pin:digest(bytes),files:plan}));
