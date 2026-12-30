import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

type Row={before:Uint8Array|null;after:Uint8Array};
const generated=join(import.meta.dirname,"🗑️generated"),option=process.argv[2];
assert((option==="--check"||option==="--write")&&process.argv.length===3);
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function bytes(path:string,pin?:string){
 const info=await lstat(path);
 assert(info.isFile()&&!info.isSymbolicLink(),path);
 const value=await readFile(path);
 if(pin!==undefined)assert.equal(digest(value),pin,path);
 return value;
}
const json=async(path:string,pin:string)=>JSON.parse((await bytes(path,pin)).toString("utf8"));
const optional=async(path:string)=>bytes(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error});
const compact=async(id:string,pin:string)=>{
 const where=join(generated,id),stage=await json(join(where,"stage.json"),pin),rows=new Map<string,Row>();
 assert.equal(stage.id,id);
 assert.deepEqual(stage.deletes,[]);
 assert.deepEqual(Object.keys(stage.bases).sort(),Object.keys(stage.blobs).sort());
 for(const [path,after] of Object.entries(stage.blobs as Record<string,string>)){
  const base=stage.bases[path];
  rows.set(path,{before:base===null?null:await bytes(join(where,"base",base),base),after:await bytes(join(where,"blob",after),after)});
 }
 return rows;
};
const projectionDir=join(generated,"native-scope-projection");
const scope=await json(join(projectionDir,"manifest.json"),"05854def3f02d2cc7074e8e6500e2fec44da742cbb4079b1d32157b8fab4b7c0");
const worker:string=scope.path;
const r=join(generated,"r"),rData=await json(join(r,"stage.json"),"9a0ab0a9553cd3e6bbd587f87c05d697289fe58c865024ed0f1cbaf5966064e5");
assert.deepEqual(Object.keys(rData.bases),[worker]);
assert.deepEqual(rData.deletes,[]);
const rRows=new Map<string,Row>();
for(const path of new Bun.Glob("**/*").scanSync({cwd:join(r,"tree"),onlyFiles:true})){
 const before=await optional(path);
 if(path===worker)assert(before&&digest(before)===scope.live);
 else assert.equal(before,null,path);
 rRows.set(path,{before,after:await bytes(join(r,"tree",path))});
}
assert.equal(rRows.size,4);
const pwRows=await compact("pw","f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556");
const qRows=await compact("q10","1c71fbfb7d75d39cb95670cfc11e5ca4a73a1b5246ec5278b02ba342e322cee5");
async function project(rows:Map<string,Row>,label:string,before?:Uint8Array){
 const row=rows.get(worker),changes=scope.entries.filter((entry:any)=>entry.label===label);
 assert(row&&changes.length===1);
 const [{source,after}]=changes;
 assert.equal(digest(row.after),source);
 rows.set(worker,{before:before??row.before,after:await bytes(join(projectionDir,"blob",after),after)});
}
await project(rRows,"r");
await project(pwRows,"pw",rRows.get(worker)!.after);
const qScopeDir=join(generated,"q10-native-scope"),scopeData=await json(join(qScopeDir,"manifest.json"),"b165a52632d2a127a909874f2ca68fb995fb8b938ee1c8abab4b0c0dd93b9b13");
assert.equal(scopeData.live,scope.live);
const [successor]=scopeData.entries;
assert.equal(scopeData.entries.length,1);
assert.equal(successor.path,worker);
assert.equal(digest(qRows.get(worker)!.after),successor.base);
qRows.set(worker,{before:pwRows.get(worker)!.after,after:await bytes(join(qScopeDir,"blob",successor.after),successor.after)});
const fixtureDir=join(generated,"q9-terminal-fixtures"),fixture=await json(join(fixtureDir,"manifest.json"),"f20c097f6221f534e5aaca4770c336ae9fe9ce7459e44879f92222af83400bcf");
for(const {path,base,after} of fixture.entries){
 assert(!qRows.has(path),path);
 qRows.set(path,{before:await bytes(path,base),after:await bytes(join(fixtureDir,"blob",after),after)});
}
const prepared=new Map<string,Uint8Array>();
const cuts=[
 ["r2","Combine the published core fetch and current native worker origin scope",rRows],
 ["pw2","Retain core cancellation under the current native worker origin scope",pwRows],
 ["q11","Bind Original custody and preserve the native worker origin scope",qRows],
] as const;
const scratch=join(generated,"native-worker-rebase-assembly");
const emitted=[];
for(const [id,title,rows] of cuts){
 const bases:Record<string,string|null>={},blobs:Record<string,string>={},base=new Map<string,Uint8Array>(),blob=new Map<string,Uint8Array>();
 for(const [path,row] of rows){
  assert(resolve(path).length<=256&&path.split("/").every(part=>part&&part!==".."&&part!=="."),path);
  const prior=prepared.get(path)??await optional(path);
  const expected=row.before===null?null:digest(row.before);
  assert.equal(prior===null?null:digest(prior),expected,path);
  bases[path]=expected;
  if(expected!==null)base.set(expected,row.before!);
  const after=digest(row.after);
  blobs[path]=after;
  blob.set(after,row.after);
  prepared.set(path,row.after);
 }
 const data=JSON.stringify({version:1,id,lane:"agent",title,bases,deletes:[],blobs},null,2)+"\n";
 emitted.push({id,data,base,blob});
 console.log(JSON.stringify({id,sha256:digest(data),count:rows.size,workerBase:bases[worker],workerAfter:blobs[worker]}));
}
if(option==="--write"){
 for(const {id} of emitted)assert.equal(await lstat(join(generated,id)).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error}),null,id);
 await mkdir(scratch,{mode:0o700});
 for(const {id,data,base,blob} of emitted){
  const root=join(scratch,id);
  await mkdir(join(root,"base"),{recursive:true,mode:0o700});
  await mkdir(join(root,"blob"),{mode:0o700});
  for(const [kind,files] of [["base",base],["blob",blob]] as const)for(const [pin,file] of files)
   await writeFile(join(root,kind,pin),file,{flag:"wx",mode:0o644});
  await writeFile(join(root,"stage.json"),data,{flag:"wx",mode:0o644});
  await rename(root,join(generated,id));
 }
}
