import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join,relative} from "node:path";
import {spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
const root=process.cwd(),module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const {snapshotFillHashesV1}=await import(pathToFileURL(join(root,module,"📸️snapshot/🧮️digest/📁️files/🟦️.ts")).href);
const paths:string[]=[];
function select(directory:string){
 for(const entry of readdirSync(directory,{withFileTypes:true}).sort((a,b)=>a.name.localeCompare(b.name))){
  if(paths.length>=1032)return;
  const full=join(directory,entry.name);
  if(entry.isDirectory()&&!entry.name.startsWith(".")&&!["target","node_modules"].includes(entry.name))select(full);
  else if(entry.isFile()&&/\.(ts|rs|mjs|json)$/u.test(entry.name)&&lstatSync(full).size<=65536)paths.push(relative(root,full).split("\\").join("/"));
 }
}
select(join(root,module));assert.equal(paths.length,1032);
const oracle=spawnSync("python3",["-I","-c","import json,sys,hashlib;print(json.dumps({p:hashlib.sha256(open(p,'rb').read()).hexdigest() for p in json.load(sys.stdin)}))"],{cwd:root,input:JSON.stringify(paths),encoding:"utf8",maxBuffer:2**21});
assert.equal(oracle.status,0,oracle.stderr);const expected=Object.entries(JSON.parse(oracle.stdout));
for(const mode of ["sync","native","stream","stream","native","sync"]){
 const entries=Object.fromEntries(paths.map(path=>[path,["0:0:0:",null]]));
 process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=process.argv[2]!;
 process.env.SEMIO_ADMITTED_SOURCE_DIGESTS_V1=mode==="native"?"1":"0";
 const start=performance.now();
 if(mode==="sync")for(const path of paths)entries[path]![1]=createHash("sha256").update(readFileSync(path)).digest("hex");
 else await snapshotFillHashesV1(root,root,entries,paths);
 const ms=performance.now()-start;
 assert.deepEqual(paths.map(path=>[path,entries[path]![1]]),expected);
 console.log(JSON.stringify({mode,paths:paths.length,ms}));
}
