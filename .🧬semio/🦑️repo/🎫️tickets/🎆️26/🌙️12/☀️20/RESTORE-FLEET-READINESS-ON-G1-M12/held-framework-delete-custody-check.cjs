const assert = require("node:assert/strict"); const {createHash}=require("node:crypto"); const {lstatSync,readFileSync}=require("node:fs"); const {join}=require("node:path");
const root=process.argv[2]; const rows=readFileSync(join(root,"working.jsonl"),"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
assert.equal(rows.length,92); const seen=new Set(); let bytes=0;
for(const {working, archive, path} of rows){
 assert(!seen.has(path)); seen.add(path); assert(/^[0-9]{3}\.blob$/u.test(archive.blob));
 const file=join(root,archive.blob); const st=lstatSync(file);
 assert(st.isFile()); assert.equal(st.mode&0o077,0);
 const raw=readFileSync(file); bytes+=raw.length;
 assert.equal(raw.length,working.bytes);
 assert.equal(createHash("sha256").update(raw).digest("hex"),working.sha256);
}
assert.equal(bytes,714568); assert.equal(rows.filter(row=>row.status==="file-differs-from-held-register").length,1);
console.log(JSON.stringify({files:rows.length,bytes,distinctWorkingVariants:1}));