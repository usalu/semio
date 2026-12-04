import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {readFile,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=dirname(fileURLToPath(import.meta.url)),workspace=resolve(ticket,"../../../../../../..");
const owner=resolve(process.argv[2]);
const {captureCheckoutSnapshotV1,checkoutRowsTextV1}=await import(pathToFileURL(owner).href);
const fixture=JSON.parse(await readFile(join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/canonical-order.json"),"utf8"));
const rows=Object.freeze(fixture.paths.map((path,index)=>index%2
 ?{kind:"file",path,sha256:"0".repeat(64),bytes:0,executable:false}
 :{kind:"link",path,target:"target"}));
const oracle=JSON.parse(execFileSync("python3",["-I","-c",`
import hashlib,json,sys
rows=sorted(json.load(sys.stdin),key=lambda row:row["path"].encode("utf-8"))
text="".join("f\\t"+row["path"]+"\\t"+row["sha256"]+"\\t-\\n" if row["kind"]=="file"
             else "l\\t"+row["path"]+"\\t"+row["target"]+"\\n" for row in rows)
print(json.dumps({"order":[row["path"] for row in rows],"text":text,"digest":hashlib.sha256(text.encode("utf-8")).hexdigest()}))
`],{input:JSON.stringify(rows),encoding:"utf8"}));
assert.deepEqual(oracle.order,fixture.order);
assert.equal(checkoutRowsTextV1(rows),oracle.text);
assert.deepEqual(rows.map(row=>row.path),fixture.paths);

const scratch=await mkdtemp(join(ticket,"🗑️generated","o-")),workspaceRoot=join(scratch,"w"),state=join(scratch,"s");
try{
 await mkdir(workspaceRoot);
 for(const path of fixture.capturePaths)await writeFile(join(workspaceRoot,path),path);
 const physical=new Set(fixture.capturePaths),sort=Array.prototype.sort;
 const canonicalSorts=[];
 Array.prototype.sort=function(compare){
  if(this.length===physical.size&&this.every(value=>{
   const row=value?.row??value;
   return row?.kind==="file"&&physical.has(basename(row.path));
  }))canonicalSorts.push(this.length);
  return sort.call(this,compare);
 };
 let cut;
 try{
  cut=await captureCheckoutSnapshotV1({workspace:workspaceRoot,state,entries:fixture.capturePaths,readOnly:false,retention:{minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"}});
 }finally{Array.prototype.sort=sort;}
 assert.deepEqual(cut.rows.map(row=>row.path),fixture.captureOrder);
 assert.equal(await readFile(join(cut.root,".snapshot.rows"),"utf8"),checkoutRowsTextV1(cut.rows));
 assert.deepEqual(canonicalSorts,[fixture.capturePaths.length],"capture must sort its rows once");
 console.log(JSON.stringify({pythonTextMatch:true,fixtureDigest:oracle.digest,capturedRows:cut.rows.length,canonicalSortPasses:canonicalSorts.length}));
}finally{await rm(scratch,{recursive:true,force:true});}
