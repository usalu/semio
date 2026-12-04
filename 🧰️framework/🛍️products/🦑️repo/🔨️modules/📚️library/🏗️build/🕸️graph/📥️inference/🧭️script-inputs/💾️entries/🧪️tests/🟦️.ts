import{expect,test}from"bun:test";
import{mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{brotliDecompressSync}from"node:zlib";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{createClosureStoreV1}from"../🟨️.mjs";
import{closureStoreKeyV1}from"../../🟨️.mjs";
import fixture from "./🔣️.json";

/** 💾️ Loaded closure entries that name the same stored layers share the derived facts of a layer: the sidecar fact of a layer exists once however many entries name it (measured on the real store: 274 layers per entry, 3 766 entries held 4 GB of per-entry copies on a worker taking 180 owners). A command walk is no layer (it is one `closure-graph` row of its entry), so a sidecar names facts only. */
test("many loaded entries that share their layers hold the sidecar fact of a layer once, not once per entry",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"closure-entries-share-"));
 try{
  const directory=join(root,"ce"),store=createClosureStoreV1({directory}),pool=300,layersPer=200,entries=120;
  const layer=(key:number)=>[{kind:"file",path:"/layer/"+key,fact:{size:key}}],fact=(key:number)=>({row:{kind:"derived",path:JSON.stringify({derive:1,key,padding:"x".repeat(200)}),fact:"f"+key}});
  const pick=(entry:number)=>Array.from({length:layersPer},(_all,at)=>(entry*7+at)%pool);
  for(let entry=0;entry<entries;entry++){const keys=pick(entry);await store.save("entry-"+entry,{recipe:{fn:"fixture"},value:[entry],rows:[],layers:keys.map(layer),sidecar:{facts:keys.map(fact)}});}
  const reader=createClosureStoreV1({directory,readOnly:true});
  Bun.gc(true);const before=process.memoryUsage().heapUsed,held:any[]=[];
  for(let entry=0;entry<entries;entry++)held.push(await reader.load("entry-"+entry));
  Bun.gc(true);const grown=(process.memoryUsage().heapUsed-before)/1048576;
  expect(held.every(item=>item?.sidecar?.facts.length===layersPer&&item.digests.length===layersPer&&item.sidecar.members===undefined)).toBe(true);
  expect(held[1].sidecar.facts[0]).toEqual(fact(7));
  expect(held[0].sidecar.facts[7]).toBe(held[1].sidecar.facts[0]);
  expect(held[2].sidecar.facts[12]).toBe(held[3].sidecar.facts[5]);
  expect(new Set(held.flatMap(item=>item.sidecar.facts)).size).toBeLessThanOrEqual(pool);
  expect(grown).toBeLessThan(10);
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🔍️ `why` names the first step that makes `load` answer undefined, so a take that finds an entry absent says whether the file is missing or damaged. */
test("why names the reason an entry does not load and says loads for one that does",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"closure-entries-why-"));
 try{
  const directory=join(root,"ce"),store=createClosureStoreV1({directory});
  await store.save("present",{recipe:{fn:"fixture"},value:[1],rows:[],layers:[],sidecar:null});
  expect(await store.why("present")).toBe("loads");
  expect(await store.load("present")).not.toBeUndefined();
  expect(await store.why("never-stored")).toContain("no entry file");
  expect(await store.load("never-stored")).toBeUndefined();
  const file=join(directory,"e",readdirSync(join(directory,"e")).find(name=>name.endsWith(".json.br"))!);
  writeFileSync(file,"not brotli");
  expect(await store.why("present")).toBe("entry file unreadable");
  expect(await store.load("present")).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🔑️ Two directories of one workspace never share an open store, so a store opened where the directory resolved to the bare inference root cannot answer for the selection store: every entry of the selection would read as absent. */
test("the open store of a workspace is named by its directory and mode, not by the workspace alone",()=>{
 const key=(directory:string,bound?:{writable:boolean;limits?:Record<string,number>})=>closureStoreKeyV1("/w",directory,bound);
 expect(key("/inference/selections/a/ce")).toBe(key("/inference/selections/a/ce"));
 expect(key("/inference/selections/a/ce")).not.toBe(key("/inference/ce"));
 expect(key("/inference/selections/a/ce")).not.toBe(key("/inference/selections/b/ce"));
 expect(key("/x",{writable:true})).not.toBe(key("/x",{writable:false}));
 expect(key("/x",{writable:true})).not.toBe(key("/x",{writable:true,limits:{closureStampCacheEntries:1}}));
 expect(closureStoreKeyV1("/w","/x")).not.toBe(closureStoreKeyV1("/v","/x"));
});

test("closure publication preserves every canonical UTF-8 byte and serializes unique layers",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"closure-spool-"));
 try{
  const native=join(root,"native"),observed=join(root,"observed");
  const text=(value:unknown)=>JSON.stringify(value),hash=(value:string)=>createHash("sha256").update(value).digest("hex"),decode=(path:string)=>brotliDecompressSync(readFileSync(path)).toString("utf8");
  const rows=[...fixture.rows,{kind:"readdirNames",path:"/tree",fact:Array.from({length:22000},(_,index)=>"📜️é"+index)}];
  const valueDigest=hash(text(fixture.value)),layers=fixture.layers.map(layer=>hash(text(layer))),digest=hash(text(rows)+layers.join(",")+valueDigest);
  const expected=text({version:3,id:fixture.entry,digest,recipe:fixture.recipe,valueDigest,rows,layers,sidecar:fixture.sidecar});
  const entry={...fixture,rows},name=hash(fixture.entry)+".json.br";
  expect((await createClosureStoreV1({directory:native}).save(fixture.entry,entry)).digest).toBe(digest);
  expect(decode(join(native,"e",name))).toBe(expected);
  expect(readdirSync(join(native,"l")).sort()).toEqual([...new Set(layers)].sort().map(value=>value+".json.br"));
  for(const [index,layer]of fixture.layers.entries())expect(decode(join(native,"l",layers[index]+".json.br"))).toBe(text(layer));
  let running=0,maximum=0,writes=0;
  const store=createClosureStoreV1({directory:observed,write:async(path,bytes)=>{
   if(dirname(path)===join(observed,"l")){writes++;maximum=Math.max(maximum,++running);await Bun.sleep(5);running--;}
   writeFileSync(path,bytes);
  }});
  expect((await store.save(fixture.entry,entry)).digest).toBe(digest);
  expect({maximum,writes}).toEqual({maximum:1,writes:2});
  expect(decode(join(observed,"e",name))).toBe(expected);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("cancellation during layer publication leaves no visible entry or temporary leaf",async()=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"closure-cancel-")),controller=new AbortController(),reason=Error("graph owner cancelled");
 try{
  const store=createClosureStoreV1({directory,write:async(path,bytes)=>{writeFileSync(path,bytes);controller.abort(reason);}});
  await expect(store.save(fixture.entry,{...fixture,signal:controller.signal})).rejects.toBe(reason);
  expect(readdirSync(join(directory,"e"))).toEqual([]);
  expect(readdirSync(join(directory,"l"))).toEqual([]);
  const clean=createClosureStoreV1({directory});
  await clean.save(fixture.entry,fixture);
  expect(await clean.why(fixture.entry)).toBe("loads");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
