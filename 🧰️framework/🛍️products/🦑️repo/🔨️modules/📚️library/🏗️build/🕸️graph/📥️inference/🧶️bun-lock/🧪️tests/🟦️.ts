import {expect,test} from "bun:test";
import {bunLockGraph} from "../🟨️.mjs";
import vectors from "./owners.json" with {type:"json"};

test("workspace imports select the deepest complete path and retain the first equal owner",()=>{
 const locations=Object.entries(vectors.workspaces);
 const packages:Record<string,string[]>={dep:["dep@1.0.0"]};
 for(const [name,path] of locations){packages[name]=[name+"@workspace:"+path];packages[name+"/dep"]=["dep@2.0.0"];}
 const graph=bunLockGraph({lockfileVersion:1,workspaces:{},packages});
 for(const [file,expected] of vectors.cases){
  const owner=locations.filter(([,path])=>file===path||file.startsWith(path+"/")).sort((a,b)=>b[1].length-a[1].length)[0];
  expect(owner?owner[0]+"/dep":"dep").toBe(expected);
  expect(graph.resolveImport(file,"dep")).toBe(expected);
 }
});

test("every consumer records the lock and patch while one observation round reads each only once",async()=>{
 const fs=await import("node:fs"),{basename,join,relative}=await import("node:path"),{tmpdir}=await import("node:os");
 const {observeDetachedSyncV1,forgetRoundReadsV1,withObservedWorldV1,withObservationRoundV1}=await import("../../../../👁️observation/🟨️.mjs");
 const {readBunLockGraph,bunLockCacheHash,wire}=await import("../🟨️.mjs");
 const fixture=(await import("./lock-revisions.json")).default;
 const backing=fs.realpathSync(fs.mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"lock-pass-")));
 const root=join(tmpdir(),basename(backing)),physical=(path:string)=>join(backing,relative(root,path));
 const lock=join(root,"bun.lock"),patch=join(root,"dep.patch");
 let reads=0;
 const host={...fs,
  readFileSync(path:string){reads++;return fs.readFileSync(physical(path));},
  statSync:(path:string)=>fs.statSync(physical(path)),
  realpathSync:(path:string)=>join(root,relative(backing,fs.realpathSync(physical(path))))
 };
 wire({coordinates:{buildPath:(path:string)=>path.replaceAll("\\","/")}});
 try{
  fs.writeFileSync(physical(lock),JSON.stringify(fixture.lock));fs.writeFileSync(physical(patch),fixture.patches[0]!);
  const take=()=>observeDetachedSyncV1(()=>readBunLockGraph(root));
  const recorded=(answer:ReturnType<typeof take>)=>[...answer.rows,...answer.layers.flat()].filter(row=>row.kind==="file").map(row=>row.path).sort();
  await withObservedWorldV1(host as never,()=>withObservationRoundV1(()=>{
   const first=take(),before=reads,hash=bunLockCacheHash(),second=take();
   expect(before).toBeGreaterThan(0);
   expect(reads).toBe(before);
   expect(second.value).toBe(first.value);
   expect(recorded(first)).toEqual([lock,patch].sort());
   expect(recorded(second)).toEqual(recorded(first));
   const facts=(answer:ReturnType<typeof take>)=>[...new Set([...answer.rows,...answer.layers.flat()].map(row=>JSON.stringify(row)))].sort();
   expect(facts(second)).toEqual(facts(first));
   const other={...host,readFileSync(path:string){return path===patch?Buffer.from("other physical provider"):host.readFileSync(path);}};
   const alternate=withObservedWorldV1(other as never,take);
   expect(alternate.value.externalNodes["npm:dep"]!.data.hash).not.toBe(first.value.externalNodes["npm:dep"]!.data.hash);
   expect(take().value).toBe(first.value);
   expect(bunLockCacheHash()).toBe(hash);
   fs.writeFileSync(physical(patch),fixture.patches[1]!);
   forgetRoundReadsV1();
   expect(take().value.externalNodes["npm:dep"]!.data.hash).not.toBe(first.value.externalNodes["npm:dep"]!.data.hash);
   expect(bunLockCacheHash()).not.toBe(hash);
  }));
 }finally{fs.rmSync(backing,{recursive:true,force:true});}
});
