/** 📦 Captures standalone Pages assets and admits only reachable split chunks. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir,realpath} from "node:fs/promises";
import {join,resolve} from "node:path";
import {verifyIfcOfflineShell} from "./ifc-offline-shell-manifest.ts";

const base=[".nojekyll","404.html","CNAME","app.js","edition-worker.js","index.html","loader.js","wall.ifc"];
const chunk=/^ifc-chunk-[A-Za-z0-9]{6,32}[.]js$/u;
const sha256=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");

function verifyChunkClosure(sources:ReadonlyMap<string,Buffer>,chunks:ReadonlySet<string>):void {
  const reachable=new Set<string>();
  const pending=["app.js","edition-worker.js","loader.js"];
  const transpiler=new Bun.Transpiler({loader:"js"});
  for(let index=0;index<pending.length;index++){
    const source=sources.get(pending[index]!)!;
    if(!source.includes("ifc-chunk-"))continue;
    for(const entry of transpiler.scanImports(source)){
      if(!entry.path.startsWith("./ifc-chunk-"))continue;
      const name=entry.path.slice(2);
      assert.ok(chunk.test(name)&&chunks.has(name),"Missing or invalid standalone chunk "+name);
      if(!reachable.has(name)){reachable.add(name);pending.push(name);}
    }
  }
  assert.deepEqual([...reachable].sort(),[...chunks].sort(),"Standalone chunk roster has unreachable assets");
}

/** 🧾 Verifies the exact bundle roster, import closure, and HTML worker version. */
export function verifyStandaloneIfcAssets(sources:ReadonlyMap<string,Buffer>):void {
  const names=[...sources.keys()].sort();
  assert.deepEqual(names.filter(name=>!chunk.test(name)),names.includes("offline.js")?[...base,"offline.js"].sort():base);
  const chunks=names.filter(name=>chunk.test(name));
  verifyChunkClosure(sources,new Set(chunks));
  if(!chunks.length){
    verifyIfcOfflineShell(sources,"");
    return;
  }
  const workerHash=createHash("sha256");
  for(const file of ["edition-worker.js",...chunks].sort())workerHash.update(file).update(new Uint8Array([0])).update(sources.get(file)!);
  const version=workerHash.digest("hex").slice(0,16);
  const html=sources.get("index.html")!.toString("utf8");
  assert.equal(html.split('data-ifc-worker-version="'+version+'"').length,2,"Incorrect HTML worker version for split chunks");
  verifyIfcOfflineShell(sources,version);
}

/** 📋 Verifies the package directory before hashing the deterministic manifest. */
export async function inspectStandaloneIfcPages(candidate:string){
  const root=resolve(candidate);
  assert.equal(await realpath(root),root);
  const names=(await readdir(root)).sort();
  assert.deepEqual(names.filter(name=>!chunk.test(name)),names.includes("offline.js")?[...base,"offline.js"].sort():base);
  const sources=new Map<string,Buffer>();
  const files=await Promise.all(names.map(async path=>{
    const file=join(root,path),stat=await lstat(file);
    assert.ok(stat.isFile()&&file.length<=256,path);
    const contents=await readFile(file);
    assert.equal(contents.length,stat.size,path);
    sources.set(path,contents);
    return {path,bytes:contents.length,sha256:sha256(contents)};
  }));
  verifyStandaloneIfcAssets(sources);
  const manifest=JSON.stringify({version:1,build:"ifc-proof-of-concept",files},null,2)+"\n";
  return {root,files,manifest,sha256:sha256(manifest),bytes:files.reduce((total,file)=>total+file.bytes,0)};
}

if(import.meta.main){
  assert.ok(process.argv[2],"Provide an emitted standalone IFC directory");
  const asset=await inspectStandaloneIfcPages(process.argv[2]);
  console.log(JSON.stringify({sha256:asset.sha256,files:asset.files.length,bytes:asset.bytes}));
}
