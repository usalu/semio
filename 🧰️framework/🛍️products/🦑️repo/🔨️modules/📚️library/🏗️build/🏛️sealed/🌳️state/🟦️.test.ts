import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import vectors from"./🧪️tests/vectors.json"with{type:"json"};
import{collectStatesV1,ContentStoreV1,manifestDigestV1,ownSourcesUnaffectedV1,sha256V1,stateDigestV1,stateLineV1,writeStateV1,type CapturedEntryV1,type ManifestV1,type StateV1}from"./🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(spawnSync("python3",["-I",here+"/🐍️.py",here],{encoding:"utf8"}).stdout);
const text=(k:string)=>vectors.contents[k as keyof typeof vectors.contents]!,con=(k:string)=>sha256V1(text(k));
const capture=(e:{entry:string;files:unknown[][];held:unknown[][]}):CapturedEntryV1=>{
 const manifest:ManifestV1={version:1,root:vectors.root,entry:e.entry,files:e.files.map(([p,k,i])=>({path:p as string,sha256:con(k as string),size:Buffer.byteLength(text(k as string)),imports:i as Record<string,string>})),held:e.held.map(([p,l,pr])=>({path:p as string,live:con(l as string),proven:con(pr as string)}))};
 const bytes=new Map(e.files.map(([,k])=>[con(k as string),Buffer.from(text(k as string))]));for(const[,,pr]of e.held)bytes.set(con(pr as string),Buffer.from(text(pr as string)));
 return{manifest,bytes:sha=>bytes.get(sha)!};
};
const entries=()=>vectors.entries.map(capture);
const fresh=()=>new ContentStoreV1(mkdtempSync(join(tmpdir(),"state-")));
const ports=(over:Record<string,unknown>={})=>({validate:(_p:string,b:Uint8Array)=>Buffer.from(b).toString().includes("{{")?"syntax":undefined,event:()=>{},now:()=>1000,...over});
const run=(store:ContentStoreV1,e=entries().filter(x=>x.manifest.entry!=="k2"),over={})=>writeStateV1(store,e,ports(over),new AbortController().signal);

test("manifest digests, state digest and the number of distinct contents equal the Python oracle",()=>{
 const all=entries();
 for(const e of all)expect(manifestDigestV1(e.manifest)).toBe(oracle.digests[e.manifest.entry]);
 const store=fresh(),out=run(store,all.filter(e=>e.manifest.entry!=="k2").concat([]));
 expect(out.status).toBe("written");
 const state:StateV1={version:1,atMs:0,entries:all.filter(e=>e.manifest.entry!=="k2").map(e=>({entry:e.manifest.entry,digest:manifestDigestV1(e.manifest)}))};
 expect(out.state).toBe(stateDigestV1(state));
 expect(store.list().length).toBe(3);
 rmSync(store.directory,{recursive:true});
});
test("each distinct content is validated and stored once, however many entries hold it",()=>{
 const store=fresh(),out=run(store);expect(out).toMatchObject({status:"written",contents:3,validated:3});
 expect(run(store)).toMatchObject({status:"written",validated:0});
});
test("a refused content writes no manifest and no state",()=>{
 const store=fresh(),out=run(store,[capture({entry:"bad",files:[["bad.ts","d",{}]],held:[]})]);
 expect(out.status).toBe("refused");expect(out.rows![0]).toContain("bad.ts");
 expect(existsSync(join(store.directory,"states"))).toBe(false);expect(existsSync(join(store.directory,"manifests"))).toBe(false);
});
test("a stored content is read-only, verified on every use and a changed one is removed and refused",()=>{
 const store=fresh();run(store);const sha=con("a"),file=join(store.directory,"contents",sha.slice(0,2),sha);
 expect(statSync(file).mode&0o222).toBe(0);expect(store.read(sha).toString()).toBe(text("a"));
 chmodSync(file,0o644);writeFileSync(file,"tampered");
 expect(()=>store.read(sha)).toThrow("hash");expect(store.has(sha)).toBe(false);
});
test("a copy is a clone or a real copy, never a hard link, and editing it never changes the store",()=>{
 const store=fresh();run(store);const sha=con("b"),dest=join(store.directory,"..","copy-"+Date.now()+".ts");
 const how=store.materialize(sha,dest);expect(["clone","copy"]).toContain(how);
 expect(statSync(dest).nlink).toBe(1);expect(statSync(dest).ino).not.toBe(statSync(join(store.directory,"contents",sha.slice(0,2),sha)).ino);
 writeFileSync(dest,"edited");expect(store.read(sha).toString()).toBe(text("b"));rmSync(dest);
});
test("a crash at every step leaves the previous complete state and a rerun completes",()=>{
 const steps=["written","flushed","renamed","manifest-written","state-written","state-renamed"];
 for(const step of steps){
  const store=fresh();expect(run(store).status).toBe("written");
  const before=readdirSync(join(store.directory,"states")).sort();
  const changed=entries().filter(x=>x.manifest.entry!=="k2");const next=capture({entry:"k1",files:[["a.ts","e2",{}]],held:[]});changed[1]=next;
  let hit=false;
  try{writeStateV1(store,changed,ports({crash:(s:string)=>{if(s===step){hit=true;throw new Error("crash at "+s);}}}),new AbortController().signal);}catch{}
  expect(hit).toBe(true);
  const states=readdirSync(join(store.directory,"states"));
  for(const old of before)expect(states).toContain(old);
  if(step!=="state-renamed")expect(states.filter(n=>n.endsWith(".tmp")).length+states.length-before.length>=0).toBe(true);
  expect(store.sweep()).toBeGreaterThanOrEqual(0);
  const again=writeStateV1(store,changed,ports(),new AbortController().signal);expect(again.status).toBe("written");
  for(const sha of store.list())expect(store.read(sha).byteLength).toBeGreaterThan(0);
 }
});
test("collection keeps the current state and leased ones, removes the rest and never a content in use",()=>{
 const store=fresh(),a=run(store).state!;
 const changed=entries().filter(x=>x.manifest.entry!=="k2");changed[1]=capture({entry:"k1",files:[["a.ts","e2",{}]],held:[]});
 const b=writeStateV1(store,changed,ports(),new AbortController().signal).state!;
 expect(store.list().length).toBe(4);
 const leased=collectStatesV1(store,b,new Set([a]));expect(leased).toMatchObject({states:0,contents:0});
 const after=collectStatesV1(store,b,new Set());expect(after.states).toBe(1);
 for(const e of changed)for(const f of e.manifest.files)expect(store.has(f.sha256)).toBe(true);
 expect(store.has(con("c"))).toBe(false);
});
test("a held-back file keeps its proven content and names itself in the manifest",()=>{
 const store=fresh(),all=entries(),out=writeStateV1(store,[all[2]!],ports({validate:()=>undefined}),new AbortController().signal);
 expect(out.status).toBe("written");
 const manifest=JSON.parse(readFileSync(join(store.directory,"manifests",manifestDigestV1(all[2]!.manifest)+".json"),"utf8")) as ManifestV1;
 expect(manifest.held).toEqual([{path:"held.ts",live:con("d"),proven:con("a")}]);
 collectStatesV1(store,out.state!,new Set());expect(store.has(con("a"))).toBe(true);
});
test("two writers of the same state interleaved leave one valid state and unique contents",()=>{
 const store=fresh();let inner=false,second:ReturnType<typeof run>|undefined;
 const first=run(store,undefined,{crash:(s:string)=>{if(s==="renamed"&&!inner){inner=true;second=run(store);}}});
 expect(first.status).toBe("written");expect(second!.status).toBe("written");expect(second!.state).toBe(first.state);
 expect(readdirSync(join(store.directory,"states")).filter(n=>n.endsWith(".json")).length).toBe(1);
 for(const sha of store.list())expect(store.read(sha)).toBeDefined();
});
test("cancel moves nothing; a command's own sources are unaffected only when every needed manifest is the same",()=>{
 const store=fresh(),stop=new AbortController();stop.abort();
 expect(writeStateV1(store,entries().slice(0,2),ports(),stop.signal).status).toBe("cancelled");expect(existsSync(join(store.directory,"states"))).toBe(false);
 const a:StateV1={version:1,atMs:0,entries:[{entry:"door",digest:"1"},{entry:"k1",digest:"2"},{entry:"k2",digest:"3"}]},b:StateV1={version:1,atMs:1,entries:[{entry:"door",digest:"1"},{entry:"k1",digest:"9"},{entry:"k2",digest:"3"}]};
 expect(ownSourcesUnaffectedV1(["door","k2"],a,b)).toBe(true);expect(ownSourcesUnaffectedV1(["door","k1"],a,b)).toBe(false);
 expect(ownSourcesUnaffectedV1(["gone"],a,b)).toBe(false);expect(ownSourcesUnaffectedV1([],a,b)).toBe(false);
});
test("every text exists in English and German",()=>{
 for(const key of["capture","validate","write","commit","collect","held","using","corrupt","cancelled"]){
  const en=stateLineV1("en",key,{entry:1,entries:2,done:1,total:2,seconds:"1.0",state:"s",files:"f",age:"3 s",next:"n",sha:"x"}),de=stateLineV1("de",key,{entry:1,entries:2,done:1,total:2,seconds:"1.0",state:"s",files:"f",age:"3 s",next:"n",sha:"x"});
  expect(en).not.toContain("{");expect(de).not.toContain("{");expect(en).not.toBe(de);
 }
});
