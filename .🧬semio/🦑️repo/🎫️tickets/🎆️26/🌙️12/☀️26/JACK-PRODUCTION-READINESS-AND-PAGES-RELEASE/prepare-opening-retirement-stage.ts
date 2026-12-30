import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join,relative} from "node:path";
import {openingHostRetirementV1} from "./opening-host-retirement-transform";

const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),stage=join(generated,"q3"),pending=stage+"-tmp";
const hash=(text:Uint8Array|string)=>createHash("sha256").update(text).digest("hex");
async function pinned(path:string,sha:string){
 const bytes=await readFile(path);assert.equal(hash(bytes),sha,path);return bytes.toString("utf8");
}
type Change={path:string;base:string|null;before:string|null;after:string};
const changes:Change[]=[];
const workers=join(generated,"opening-worker"),core=join(generated,"core-steady");
const workerInventory=JSON.parse(await pinned(join(workers,"inventory.json"),"c56b14d82c4c8c6e314336f848d08b9438fcb51c9449c2fdd8a9265a7c3e5931"));
assert.equal(workerInventory.requires,"pw");
for(const row of workerInventory.entries){
 const before=await pinned(row.file==="worker.ts"?join(core,"worker.ts"):join(root,row.path),row.base);
 changes.push({path:row.path,base:row.base,before,after:await pinned(join(workers,row.file),row.after)});
}
const host=join(generated,"hostretire");
const hostInventory=JSON.parse(await readFile(join(host,"manifest.json"),"utf8"));
assert.equal(hostInventory.patchSha256,"809a60eba8a1a26dd864fd2cb585fbe43decd67125f8715a642367ed1863e237");
const patch=await pinned(join(host,"candidate.patch"),hostInventory.patchSha256);
const chunks=patch.split(/(?=^diff --git )/m).filter(Boolean);
assert.equal(chunks.length,hostInventory.files.length);
for(const [i,row] of hostInventory.files.entries()){
 const before=await pinned(join(root,row.path),row.pre);
 const lines=chunks[i]!.split("\n");
 assert.equal(lines[0],"diff --git a/"+row.path+" b/"+row.path);
 const index=lines.findIndex(line=>line.startsWith("@@ "));
 const hunk=/^@@ -(\d+),(\d+) \+(\d+),(\d+) @@$/.exec(lines[index]!);
 assert(hunk);
 const old=lines.slice(index+1).filter(line=>line.startsWith("-")).map(line=>line.slice(1));
 const post=lines.slice(index+1).filter(line=>line.startsWith("+")).map(line=>line.slice(1));
 assert.equal(old.length,Number(hunk[2]));assert.equal(post.length,Number(hunk[4]));
 const body=before.split("\n"),offset=Number(hunk[1])-(old.length?1:0);
 assert.deepEqual(body.slice(offset,offset+old.length),old);
 body.splice(offset,old.length,...post);
 const after=body.join("\n");
 assert.equal(hash(after),row.post,row.path);
 if(row.path.includes("/🪪️exact-activation/")||row.path.includes("/📬️request-transport/"))assert.equal(after,openingHostRetirementV1(join(root,row.path),before),row.path);
 changes.push({path:row.path,base:row.pre,before,after});
}

const dir="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/🚪️lifetime";
const lifetime=join(dir,"🟦️.ts"),normal=await readFile(join(root,lifetime),"utf8");
const outdated=`    const emitted = shardWorkerSource();
    const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
    expect(emitted.split(JSON.stringify(clocks)).length).toBe(2);
    const nodeWorker = emitted.replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));`;
assert.equal(normal.split(outdated).length,2);
const lifetimeAfter=normal.replace(outdated,"    const nodeWorker = shardWorkerSource();")
 .replace('import { test, expect } from "bun:test";','import { test, expect } from "bun:test";\nimport "./opening-retirement.test.ts";');
changes.push({path:lifetime,base:hash(normal),before:normal,after:lifetimeAfter});
const testsDir=join(root,dir);
const local=(path:string)=>relative(testsDir,join(root,path)).replaceAll("\\","/");
const scope=await readFile(join(ticket,"opening-worker-owned.test.ts"),"utf8");
const funded=await readFile(join(ticket,"opening-worker-funded.test.ts"),"utf8");
const authorImports=funded.split("\n").filter(line=>line.startsWith("import ")&&!/from "bun:test"|from "node:vm"|import \{ shardWorkerSource \}/.test(line));
const authored=(scope.replace('from "./opening-dispose.json"','from "./opening-retirement.json"')+"\n"+authorImports.join("\n")+"\n"+funded.split("\n").filter(line=>!line.startsWith("import ")).join("\n"))
 .replace(/from "(?:\.\.\/){7}([^"]+)"/gu,(_reference,path:string)=>'from "'+local(path)+'"');
changes.push({path:join(dir,"opening-retirement.test.ts"),base:null,before:null,after:authored});
changes.push({path:join(dir,"opening-retirement.json"),base:null,before:null,after:await readFile(join(ticket,"opening-dispose.json"),"utf8")});
assert.equal(new Set(changes.map(row=>row.path)).size,11);
await assert.rejects(lstat(stage),{code:"ENOENT"});
await mkdir(pending);
try{
 const bases:Record<string,string|null>={},blobs:Record<string,string>={},files=new Map<string,string>();
 for(const row of changes){
  if(row.base===null)await assert.rejects(lstat(join(root,row.path)),{code:"ENOENT"});
  bases[row.path]=row.base;
  const after=hash(row.after);
  blobs[row.path]=after;
  files.set("blob/"+after,row.after);
  if(row.before!==null){assert.equal(hash(row.before),row.base);files.set("base/"+row.base,row.before);}
 }
 await mkdir(join(pending,"blob"));
 await mkdir(join(pending,"base"));
 for(const [name,bytes] of files){const path=join(pending,name);assert(path.length<=256);await writeFile(path,bytes,{flag:"wx"});}
 const metadata=JSON.stringify({version:1,id:"q3",lane:"agent",title:"Retire cancelled actor openings on their exact retained Original",bases,deletes:[],blobs},null,2)+"\n";
 await writeFile(join(pending,"stage.json"),metadata,{flag:"wx"});
 await rename(pending,stage);
 console.log(JSON.stringify({stage:"q3",requires:"pw",entries:changes.length,sha256:hash(metadata)}));
}catch(error){await rm(pending,{recursive:true,force:true});throw error;}
