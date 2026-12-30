import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,lstat} from "node:fs/promises";
import {join} from "node:path";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function relation(working:any, row:any){
 if(!working.stable)return "unverified";
 if(working.kind!=="absent"&&working.kind!=="file")return "working-non-file";
 const [op,sha,size,exe]=row.operation;
 const queue=working.kind==="absent"?op==="delete":op==="put"&&sha===working.sha256&&size===working.bytes&&exe===Boolean(working.mode&0o100);
 const stage=working.kind==="absent"?row.stagedMode==="000000":working.sha256===row.stagedSha256&&row.stagedMode===(working.mode&0o100?"100755":"100644");
 return stage?(queue?"both":"staged-only"):(queue?"queued-only":"distinct");
}
const fixture=JSON.parse(await readFile(join(import.meta.dir,"queue-overlap-working-cases.json"),"utf8"));
for(const test of fixture){
 const working=test.working===null?{kind:"absent",stable:true}:{kind:"file",stable:true,mode:0o644,sha256:digest(test.working),bytes:Buffer.byteLength(test.working)};
 const row={stagedMode:test.stage===null?"000000":"100644",stagedSha256:test.stage===null?null:digest(test.stage),operation:test.queue===null?["delete"]:["put",digest(test.queue),Buffer.byteLength(test.queue),false]};
 assert.equal(relation(working,row),test.expected);
}
const archive=process.argv[2]!;
const rows=(await readFile(join(archive,"working.jsonl"),"utf8")).trimEnd().split("\n").map(line=>JSON.parse(line));
const expected=JSON.parse(await readFile(join(archive,"summary.json"),"utf8"));
const relations:Record<string,number>={},classes:Record<string,number>={};
let fileBytes=0,files=0;
const seen=new Set<string>();
for(const row of rows){
 assert(!seen.has(row.path));seen.add(row.path);
 const working=row.working;
 const result=relation(working,row);
 assert.equal(result,row.relation);
 relations[result]=(relations[result]??0)+1;
 classes[working.kind]=(classes[working.kind]??0)+1;
 if(working.kind!=="file")continue;
 assert(/^[0-9]{5}$/u.test(working.blob));
 const path=join(archive,"blobs",working.blob);
 const metadata=await lstat(path);
 assert(metadata.isFile()&&(metadata.mode&0o077)===0);
 const body=await readFile(path);
 assert(body.length===metadata.size&&body.length===working.bytes&&digest(body)===working.sha256);
 fileBytes+=body.length;files++;
}
assert.deepEqual(relations,expected.relations);
assert.deepEqual(classes,expected.classes);
assert.equal(fileBytes,expected.fileBytes);
assert.equal(rows.length,expected.rows);
console.log(JSON.stringify({fixtureCases:fixture.length,rows:rows.length,files,bytes:fileBytes,relations}));
