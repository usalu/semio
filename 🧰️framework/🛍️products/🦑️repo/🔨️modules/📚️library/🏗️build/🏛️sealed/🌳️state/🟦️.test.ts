import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,existsSync,mkdtempSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import vectors from"./🧪️tests/vectors.json"with{type:"json"};
import native from"../../📥️source/🔏️closure/🧱️materialization/🧪️tests/manifest.json"with{type:"json"};
import sealedPolicy from"../🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{contentStoreDirectoryV1,ContentStoreV1,collectContentsV1,contentPathV1,leaseContentsV1,leasedContentsV1,manifestContentsV1,manifestDigestV1,manifestTextV1,ownSourcesUnaffectedV1,pinContentsV1,pinnedContentsV1,sha256V1,stateDigestV1,stateLineV1,type ManifestV1,type StateV1}from"./🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(spawnSync("python3",["-I",here+"/🐍️.py",here],{encoding:"utf8"}).stdout);
const text=(k:string)=>vectors.contents[k as keyof typeof vectors.contents]!,con=(k:string)=>sha256V1(text(k));
const manifest=(e:{entry:string;files:unknown[][]}):ManifestV1=>({version:1,root:vectors.root,entry:e.entry,files:e.files.map(([p,k,i])=>({path:p as string,sha256:con(k as string),size:Buffer.byteLength(text(k as string)),imports:i as Record<string,string>}))});
const fresh=()=>new ContentStoreV1(mkdtempSync(join(tmpdir(),"state-")));
const put=(store:ContentStoreV1,k:string,crash?:(step:string)=>void)=>store.put(con(k),Buffer.from(text(k)),crash);

test("manifest digests, state digest and the number of distinct contents equal the Python oracle, with names in UTF-8 byte order",()=>{
 const all=vectors.entries.map(manifest);
 for(const m of all)expect(manifestDigestV1(m)).toBe(oracle.digests[m.entry]);
 expect(stateDigestV1({version:1,atMs:0,entries:all.map(m=>({entry:m.entry,digest:manifestDigestV1(m)}))})).toBe(oracle.state);
 expect(new Set(all.flatMap(m=>manifestContentsV1(manifestTextV1(m)))).size).toBe(oracle.distinct);
});
test("the canonical manifest text equals the one the native materializer writes for the shared vector",()=>{
 const files=native.files.map(file=>({path:file.path,sha256:sha256V1(file.content),size:Buffer.byteLength(file.content),imports:file.imports as Record<string,string>}));
 expect(manifestTextV1({version:1,root:"@ROOT@",entry:native.entry,files})).toBe(native.expected);
});
test("a stored content is read-only, verified on every use and a changed one is removed and refused",()=>{
 const store=fresh();expect(put(store,"a")).toBe(Buffer.byteLength(text("a")));expect(put(store,"a")).toBe(0);
 const file=contentPathV1(store.directory,con("a"));
 expect(statSync(file).mode&0o222).toBe(0);expect(store.read(con("a")).toString()).toBe(text("a"));
 chmodSync(file,0o644);writeFileSync(file,"tampered");
 expect(()=>store.read(con("a"))).toThrow("hash");expect(store.has(con("a"))).toBe(false);
});
test("bytes that do not match their hash are never stored",()=>{
 const store=fresh();expect(()=>store.put(con("a"),Buffer.from("other"))).toThrow("do not match");expect(store.list()).toEqual([]);
});
test("a copy is a clone or a real copy, never a hard link, and editing it never changes the store",()=>{
 const store=fresh();put(store,"b");const dest=join(store.directory,"..","copy-"+Date.now()+".ts");
 expect(["clone","copy"]).toContain(store.materialize(con("b"),dest));
 expect(statSync(dest).nlink).toBe(1);expect(statSync(dest).ino).not.toBe(statSync(contentPathV1(store.directory,con("b"))).ino);
 writeFileSync(dest,"edited");expect(store.read(con("b")).toString()).toBe(text("b"));rmSync(dest);
});
test("a crash at every step of a store leaves no visible partial content, and the same put completes afterwards",()=>{
 for(const step of["written","flushed","renamed"]){
  const store=fresh();let hit=false;
  try{put(store,"a",s=>{if(s===step){hit=true;throw new Error("crash at "+s);}});}catch{}
  expect(hit).toBe(true);
  if(step!=="renamed")expect(store.has(con("a"))).toBe(false);
  else expect(store.read(con("a")).toString()).toBe(text("a"));
  expect(store.sweep()).toBeGreaterThanOrEqual(0);put(store,"a");expect(store.read(con("a")).toString()).toBe(text("a"));expect(store.list()).toEqual([con("a")]);
 }
});
test("two writers of one content leave one valid content",()=>{
 const store=fresh();let inner=false;
 put(store,"b",s=>{if(s==="flushed"&&!inner){inner=true;put(store,"b");}});
 expect(store.list()).toEqual([con("b")]);expect(store.read(con("b")).toString()).toBe(text("b"));
});
test("the collection keeps what a manifest, a live lease or a pin names, takes only quiet unnamed contents, and never one in use",()=>{
 const store=fresh();for(const k of["a","b","c","e2"])put(store,k);
 const old=new Date(Date.now()-3600_000);for(const k of["a","b","c","e2"])utimesSync(contentPathV1(store.directory,con(k)),old,old);
 const named=new Set([con("a")]),release=leaseContentsV1(store,[con("b")],Date.now());
 pinContentsV1(store,"tool",[con("c")],Date.now());
 expect(collectContentsV1(store,named,new Set([...leasedContentsV1(store,Date.now(),1e9),...pinnedContentsV1(store)]),Date.now(),600_000)).toMatchObject({removed:1});
 expect(store.has(con("a"))&&store.has(con("b"))&&store.has(con("c"))&&!store.has(con("e2"))).toBe(true);
 release();pinContentsV1(store,"tool",[],Date.now());
 expect(collectContentsV1(store,named,new Set([...leasedContentsV1(store,Date.now(),1e9),...pinnedContentsV1(store)]),Date.now(),600_000).removed).toBe(2);
 expect(store.list()).toEqual([con("a")]);
});
test("a fresh unnamed content is never taken (its manifest is written after it)",()=>{
 const store=fresh();put(store,"a");expect(collectContentsV1(store,new Set(),new Set(),Date.now(),600_000).removed).toBe(0);
 put(store,"a");expect(store.has(con("a"))).toBe(true);
});
test("a lease whose owner is gone protects nothing and is removed",()=>{
 const store=fresh();leaseContentsV1(store,[con("a")],Date.now(),2147483646);
 expect(leasedContentsV1(store,Date.now(),1e9).size).toBe(0);expect(existsSync(join(store.directory,"leases"))).toBe(true);
});
test("a command's own sources are unaffected only when every needed manifest is the same",()=>{
 const a:StateV1={version:1,atMs:0,entries:[{entry:"door",digest:"1"},{entry:"k1",digest:"2"},{entry:"k2",digest:"3"}]},b:StateV1={version:1,atMs:1,entries:[{entry:"door",digest:"1"},{entry:"k1",digest:"9"},{entry:"k2",digest:"3"}]};
 expect(ownSourcesUnaffectedV1(["door","k2"],a,b)).toBe(true);expect(ownSourcesUnaffectedV1(["door","k1"],a,b)).toBe(false);
 expect(ownSourcesUnaffectedV1(["gone"],a,b)).toBe(false);expect(ownSourcesUnaffectedV1([],a,b)).toBe(false);
});
test("every text exists in English and German",()=>{
 for(const key of["write","collect","using"]){
  const values={done:1,total:2,seconds:"1.0",files:"f",state:"s",age:"3 s",next:"n"},en=stateLineV1("en",key,values),de=stateLineV1("de",key,values);
  expect(en).not.toContain("{");expect(de).not.toContain("{");expect(en).not.toBe(de);
 }
});

test("the store directory a build tool names equals the cache directory of the sealed policy",()=>{
 expect(schema.definitions.Policy.const.store).toBe(sealedPolicy.cacheDirectory);expect(contentStoreDirectoryV1("/w")).toBe("/w/"+sealedPolicy.cacheDirectory);
});
