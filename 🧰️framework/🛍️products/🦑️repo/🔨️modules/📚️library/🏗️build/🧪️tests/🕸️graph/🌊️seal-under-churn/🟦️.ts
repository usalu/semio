/** 🌊️ Contract: a read of a tree that changes while it is read seals in bounded time, with work proportional to the changes, and an owner whose file changed after its observation is stale in the NEXT read only (200 seeded worlds, the real `loadBuildGraphAttemptV1` and the real owner facts memo over a model tree whose files change on a logical clock). */
import{test,expect}from"bun:test";
import Ajv from"ajv";
import{createHash}from"node:crypto";
import authoritySchema from"../../../🧬️schema/📥️authority.json";
import retrySchema from"../../../🕸️graph/🔁retry/🧬️schema/🔣️.json";
import{encodeAuthorityObservationsV1}from"../../../👁️observation/🔢️row-table/🟨️.mjs";
import{ROUNDS,world}from"./🏗️world.ts";
const staleRows=(state:ReturnType<typeof world>)=>state.receipt().observations.filter(row=>(state.tree.get(row.path)??0)!==row.fact.version);
const holderOf=(state:ReturnType<typeof world>,path:string)=>state.names.find(name=>path.startsWith(name+"/"))??"(workspace)";
const WORLDS=200;

test("a tree that changes during the read is sealed in bounded rounds, with work proportional to the changes (200 seeded worlds)",async()=>{
 let sealedLater=0,quiet=0;
 for(let seed=1;seed<=WORLDS;seed++){
  const state=world(seed),graph=await state.run();
  expect(graph,"world "+seed+" sealed").toBeDefined();
  expect(state.counts.discovered,"world "+seed+" rounds").toBeLessThanOrEqual(1+ROUNDS);
  expect(state.lines.filter(line=>line.startsWith("[graph-retry] ")),"world "+seed+" no restart").toHaveLength(0);
  const readers=(file:string)=>state.changes.filter(each=>each===file).length;
  for(const name of state.names){
   expect(state.inferred[name]!,"world "+seed+" inferences of "+name).toBeLessThanOrEqual(1+readers(name+"/src"));
   expect(state.observed[name]!,"world "+seed+" observations of "+name).toBeLessThanOrEqual(1+readers(name+"/manifest")+readers("tooling/shared.ts"));
  }
  const seal=state.receipt().seal,stale=staleRows(state);
  expect(seal.sealedWithLaterChanges,"world "+seed+" later changes").toBe(stale.length);
  expect(seal.laterChangedOwners,"world "+seed+" owners").toEqual([...new Set(stale.map(row=>holderOf(state,row.path)))].sort());
  expect(seal.mode===(stale.length===0?(state.counts.discovered===1?"quiet":"repaired"):"sealed-with-later-changes"),"world "+seed+" mode "+seal.mode).toBe(true);
  expect(Object.keys(seal.owners).length).toBeGreaterThan(0);
  if(stale.length>0)sealedLater++;else quiet++;
 }
 expect(sealedLater).toBeGreaterThan(20);expect(quiet).toBeGreaterThan(5);
},120000);

test("a change no owner reads never costs a pass: every world seals within the bound and names the rows that moved later (200 seeded worlds, the real loader over the real counting rule)",async()=>{
 let idle=0;
 for(const seed of Array.from({length:WORLDS},(_,at)=>at+1)){
  const state=world(seed,false,true),graph=await state.run();
  expect(graph,"world "+seed+" sealed").toBeDefined();
  expect(state.counts.discovered,"world "+seed+" scans").toBeLessThanOrEqual(1+ROUNDS);
  const seal=state.receipt().seal,stale=staleRows(state);
  expect(seal.sealedWithLaterChanges,"world "+seed+" later changes").toBe(stale.length);
  for(const name of state.names)expect(state.inferred[name]!,"world "+seed+" inferences of "+name).toBeLessThanOrEqual(1+state.changes.filter(each=>each===name+"/src").length);
  const only=world(seed,false,true,["workspace/root.json"]),sealed=await only.run();
  expect(sealed,"world "+seed+" idle sealed").toBeDefined();expect(only.counts.discovered,"world "+seed+" idle churn costs one scan").toBe(1);
  const line=only.lines.find(each=>each.startsWith("[graph-idle] "));
  if(line!==undefined){idle++;expect(JSON.parse(line.slice(13)).text.de.length).toBeGreaterThan(0);expect(only.receipt().seal.sealedWithLaterChanges).toBeGreaterThan(0);}
 }
 expect(idle).toBeGreaterThan(20);
},120000);

test("an owner whose file changed after its observation is stale in the next read only (200 seeded worlds)",async()=>{
 for(let seed=1;seed<=WORLDS;seed++){
  const state=world(seed);await state.run();
  const staleOwners=state.names.filter(name=>state.records.get(name)!.some(row=>(state.tree.get(row.path)??0)!==row.fact.version)),firstDiscoveries=state.counts.discovered,hadStale=staleRows(state).length>0,before={...state.inferred};
  state.quiesce();
  const second=await state.run();
  expect(second,"world "+seed+" second read").toBeDefined();
  const again=state.names.filter(name=>state.inferred[name]!>before[name]!);
  expect(again,"world "+seed+" only the stale owners are inferred again").toEqual(staleOwners);
  for(const name of again)expect(state.inferred[name]!-before[name]!).toBe(1);
  if(!hadStale)expect(state.counts.discovered,"world "+seed+" a valid seal is served as it is").toBe(firstDiscoveries);
  else{expect(state.counts.discovered).toBe(firstDiscoveries+1);const seal=state.receipt().seal;expect(seal.sealedWithLaterChanges).toBe(0);expect(seal.mode).toBe("quiet");expect(staleRows(state)).toHaveLength(0);}
 }
},120000);

test("the seal verdict and the receipt that carries it satisfy their schemas and name the digest of the rows each owner was observed with",async()=>{
 const ajv=new Ajv({strict:false,allErrors:true}),seal=ajv.compile({...retrySchema.$defs.Seal}),receipt=ajv.compile(authoritySchema);
 for(const seed of[3,17,42,99,150]){
  const state=world(seed);await state.run();
  const written=state.receipt(),rows=written.observations,groups=new Map<string,string[]>();
  expect(seal(written.seal),JSON.stringify(seal.errors)).toBe(true);
  for(const row of rows){const owner=holderOf(state,row.path);groups.set(owner,[...(groups.get(owner)??[]),JSON.stringify([row.kind,row.path,row.fact])]);}
  const independent=Object.fromEntries([...groups].sort(([left],[right])=>left<right?-1:1).map(([owner,list])=>[owner,createHash("sha256").update(list.sort().join("\n")).digest("hex")]));
  expect(written.seal.owners).toEqual(independent);
  const full={version:authoritySchema.properties.version.const,module:{implementation:"a".repeat(64),publication:"b".repeat(64)},membership:"c".repeat(64),graph:"d".repeat(64),seal:written.seal,observations:JSON.parse(encodeAuthorityObservationsV1(rows,1<<20))};
  expect(receipt(full),JSON.stringify(receipt.errors)).toBe(true);
  expect(receipt({...full,seal:{...written.seal,mode:"later"}})).toBe(false);
 }
});

test("a registry that moves at every pass seals the last completed pass once the one round budget is spent, with the owners that changed later named, and never restarts without bound",async()=>{
 const budget=()=>({used:ROUNDS-1});
 for(const seed of[3,17,42,99,150]){
  const open=world(seed,true),unspent=await open.run({used:0});
  expect(unspent,"seed "+seed+" an unspent budget restarts the read").toMatchObject({kind:"invalidated"});
  const state=world(seed,true),spent=budget(),graph=await state.run(spent);
  expect(graph,"seed "+seed+" sealed").toBeDefined();expect(graph).not.toMatchObject({kind:"invalidated"});
  expect(spent.used,"seed "+seed+" budget").toBeLessThanOrEqual(ROUNDS);
  const seal=state.receipt().seal,line=state.lines.find(each=>each.startsWith("[graph-seal] "));
  expect(JSON.parse(line!.slice(13)).membershipMoved,"seed "+seed+" later membership").toBe(true);
  expect(seal.mode,"seed "+seed+" mode").toBe("sealed-with-later-changes");
  expect(state.lines.some(each=>each.includes('"registry":"moved"')),"seed "+seed+" says why").toBe(true);
 }
},120000);
