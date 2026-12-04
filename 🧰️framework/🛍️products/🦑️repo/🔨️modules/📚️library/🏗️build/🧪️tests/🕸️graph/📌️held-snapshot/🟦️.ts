/** 📌️ Contract: a graph read bound to a source snapshot is one pass whatever the live tree does meanwhile, and two snapshots share every owner fact their difference does not touch (60 seeded worlds over the real `loadBuildGraphAttemptV1` and the real owner facts memo; cases in `./🔣️.json`, independent oracle `./🐍️.py`). */
import{test,expect}from"bun:test";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import held from"./🔣️.json";
import{FROZEN,world}from"../🌊️seal-under-churn/🏗️world.ts";
import{buildGraphScopeKeyV1}from"../../../🕸️graph/🚪️admission/🟦️.ts";

const heldOracle=JSON.parse(Bun.spawnSync(["python3","-I",join(fileURLToPath(new URL(".",import.meta.url)),"🐍️.py"),join(fileURLToPath(new URL(".",import.meta.url)),"🔣️.json")]).stdout.toString()) as Record<string,Record<string,{observed:string[];inferred:string[]}>>&{scopes:string[];roots:{bound:{workspace:string;project:string};live:{workspace:string;project:string}}};
const repairLines=(state:ReturnType<typeof world>)=>state.lines.filter(line=>/^\[graph-(repair|retry|idle)\] /u.test(line));

test("a read of a held snapshot is one pass whatever the live tree does meanwhile: no repair round, no second scan, the graph of the snapshot (60 seeded worlds, the live tree edited every 2 ms of the read)",async()=>{
 let controlRounds=0;
 for(const seed of held.seeds){
  const state=world(seed,false,false,undefined,true,true),graph=await state.run();
  expect(graph,"world "+seed+" sealed").toBeDefined();
  expect(state.changes.length,"world "+seed+" the live tree really changed during the read").toBeGreaterThan(10);
  expect(state.counts.discovered,"world "+seed+" scans").toBe(1);
  expect(repairLines(state),"world "+seed+" no repair, retry or idle round").toHaveLength(0);
  for(const name of state.names){expect(state.inferred[name],"world "+seed+" inferences of "+name).toBe(1);expect(state.observed[name],"world "+seed+" observations of "+name).toBe(1);}
  const seal=state.receipt().seal;
  expect(seal.mode,"world "+seed+" mode").toBe("quiet");expect(seal.sealedWithLaterChanges).toBe(0);
  const reference=world(seed);reference.quiesce();
  expect(graph,"world "+seed+" the graph of the snapshot").toEqual(await reference.run());
  const control=world(seed,false,false,undefined,false,true);await control.run();controlRounds+=control.counts.discovered-1;
 }
 expect(controlRounds,"the same churn on the live tree costs repair rounds").toBeGreaterThan(held.seeds.length);
},120000);

test("two snapshots that differ in one file share every owner fact that file does not touch: only the owners that read it are observed or inferred again, the graph equals a fresh read of the second snapshot",async()=>{
 for(const edit of held.edits)for(const seed of held.seeds.slice(0,24)){
  const state=world(seed,false,false,undefined,true,true);await state.run();
  const first={observed:{...state.observed},inferred:{...state.inferred}},scans=state.counts.discovered;
  state.retake(cut=>cut.set(edit.path,(cut.get(edit.path)??0)+1));
  const graph=await state.run(),expected=heldOracle[edit.id]![String(state.names.length)]!;
  expect(graph,edit.id+" "+seed+" read").toBeDefined();
  for(const name of state.names){
   expect(state.observed[name]!-first.observed[name]!,edit.id+" "+seed+" observations of "+name).toBe(expected.observed.includes(name)?1:0);
   expect(state.inferred[name]!-first.inferred[name]!,edit.id+" "+seed+" inferences of "+name).toBe(expected.inferred.includes(name)?1:0);
  }
  expect(state.counts.discovered-scans,edit.id+" "+seed+" scans").toBe(expected.observed.length+expected.inferred.length>0?1:0);
  expect(repairLines(state),edit.id+" "+seed+" no repair round").toHaveLength(0);
  const fresh=world(seed,false,false,undefined,true,true);fresh.retake(cut=>cut.set(edit.path,(cut.get(edit.path)??0)+1));
  expect(graph,edit.id+" "+seed+" equals a fresh read of the second snapshot").toEqual(await fresh.run());
 }
},120000);

test("the two roots of a read never swap: with a snapshot every project read goes to the snapshot and every store, cache and publication path to the original workspace, without one both are the workspace",async()=>{
 const expected=heldOracle.roots;
 expect(held.roots.source).toBe(FROZEN);
 for(const [mode,snapshot] of [["bound",true],["live",false]] as const){
  const state=world(1,false,false,undefined,snapshot,true);await state.run();
  expect(state.roots.workspace.length,mode+" workspace consumers").toBeGreaterThan(0);expect(state.roots.project.length,mode+" project consumers").toBeGreaterThan(0);
  expect([...new Set(state.roots.workspace)],mode+" workspace").toEqual([expected[mode].workspace]);
  expect([...new Set(state.roots.project)],mode+" project source").toEqual([expected[mode].project]);
 }
});

test("a read of a snapshot folder names its own scope: the scope of the live tree is unchanged, no two folders share one",()=>{
 const keys=held.scopes.sources.map(source=>buildGraphScopeKeyV1(held.scopes.selection as never,source??undefined));
 expect(keys).toEqual(heldOracle.scopes);
 expect(new Set(keys).size).toBe(keys.length);
});
