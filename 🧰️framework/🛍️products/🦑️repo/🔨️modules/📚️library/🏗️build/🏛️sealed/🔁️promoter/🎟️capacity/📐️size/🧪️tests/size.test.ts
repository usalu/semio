import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{Database}from"bun:sqlite";
import{expect,test}from"bun:test";
import{publicationDeferralV1,publicationProgressedV1,publicationRungV1,publicationSizeV1,publicationWatchV1}from"../🟦️.ts";
import{sealedPolicyV1}from"../../../../🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import{hostFloorMegabytesV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import{requireTestToolV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from"./size.json"with{type:"json"};

test("the rules of the vectors are the rules of the sealed policy and the flat size and ceiling are those of the machine",()=>{
 expect(fixture.rules).toEqual(sealedPolicyV1.promotion.verify.publication);
 expect(fixture.flatMegabytes).toBe(sealedPolicyV1.promotion.verify.publicationMegabytes);
 expect(fixture.ceilingMegabytes).toBe(BUILD_HOST_CAPACITY_POLICY_V1.estimates.fallbackCeilingMegabytes);
});

test("the size of a publication equals the Python oracle on every stored world",()=>{
 const basis=new Map<string,number>();
 for(const row of fixture.sizes){
  const got=publicationSizeV1({totalMegabytes:row.totalMegabytes,flatMegabytes:fixture.flatMegabytes,ceilingMegabytes:fixture.ceilingMegabytes,completed:row.completed,stopped:row.stopped,segmented:row.segmented});
  expect(got,JSON.stringify(row)).toEqual(row.expect as typeof got);
  basis.set(got.basis,(basis.get(got.basis)??0)+1);
 }
 for(const name of["flat","learned","stopped","capped"])expect(basis.get(name)??0,`vectors reach ${name}`).toBeGreaterThan(0);
});

test("the rung of a publication follows the time it waited",()=>{
 for(const row of fixture.rungs)expect(publicationRungV1(row.waitedMilliseconds),String(row.waitedMilliseconds)).toBe(row.expect as "full");
});

test("the deferral of a waiting publication equals the Python oracle: it waits until the deferral time, beyond it only while the queue progressed within the window, and never past the absolute bound",()=>{
 const verdicts=new Map<string,number>();
 for(const row of fixture.deferrals){
  const got=publicationDeferralV1({waitedMilliseconds:row.waitedMilliseconds,...row.sinceProgressMilliseconds===null?{}:{sinceProgressMilliseconds:row.sinceProgressMilliseconds}});
  expect(got,JSON.stringify(row)).toBe(row.expect as "wait");
  verdicts.set(got,(verdicts.get(got)??0)+1);
 }
 expect(verdicts.get("wait")??0).toBeGreaterThan(10);
 expect(verdicts.get("defer")??0).toBeGreaterThan(10);
});

test("progress of the queue equals the Python oracle: a request ahead left, a grant ended or the spare memory grew by the declared step",()=>{
 for(const row of fixture.progress)expect(publicationProgressedV1(row.previous,row.current),JSON.stringify(row)).toBe(row.expect);
 expect(fixture.progress.some(row=>row.expect)&&fixture.progress.some(row=>!row.expect)).toBe(true);
});

test("the watch keeps the time of the last progress, counts the first poll, forgets its baseline when the publication asks again and ignores a queue that stands still",()=>{
 let now=1000;const watch=publicationWatchV1(undefined,()=>now);
 expect(watch.since()).toBeUndefined();
 watch.observe({queued:5,active:3,spareMegabytes:100});now=1500;expect(watch.since()).toBe(500);
 now=60000;watch.observe({queued:5,active:3,spareMegabytes:100});expect(watch.since()).toBe(59000);
 watch.observe({queued:4,active:3,spareMegabytes:100});expect(watch.since()).toBe(0);
 now=70000;watch.reset();watch.observe({queued:9,active:3,spareMegabytes:100});expect(watch.since()).toBe(0);
});

test("on a 16 GB mini the learned plateau of 0.9 GB reserves 1.0 GB, the polluted peaks of the whole-tree design are capped at the declared bound, and the size fits beside the floor of 3276 MB",()=>{
 const total=16384,floor=hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,{totalMegabytes:total}),facts={totalMegabytes:total,flatMegabytes:1536,ceilingMegabytes:8192},bound=sealedPolicyV1.promotion.verify.publication.boundMegabytes;
 expect(floor).toBe(3276);
 const plateau=publicationSizeV1({...facts,completed:[940,931,900,880],stopped:[]});
 expect(plateau).toMatchObject({megabytes:1034,basis:"learned"});
 const polluted=publicationSizeV1({...facts,completed:[4031],stopped:[6555,5244]});
 expect(polluted).toMatchObject({megabytes:bound,basis:"capped"});
 expect(publicationSizeV1({...facts,completed:[4348],stopped:[]})).toMatchObject({megabytes:bound,basis:"capped"});
 for(const size of[plateau,polluted,publicationSizeV1({...facts,completed:[],stopped:[]})])expect(floor+size.megabytes).toBeLessThanOrEqual(total-4096+1);
 expect(floor+polluted.megabytes).toBeLessThan(8400);
 expect(publicationSizeV1({...facts,totalMegabytes:32768,completed:[],stopped:[]}).megabytes).toBe(1536);
 expect(publicationSizeV1({...facts,totalMegabytes:65536,completed:[8000],stopped:[]})).toMatchObject({megabytes:bound,basis:"capped"});
});

test("a segmented publication reserves what its entries measured plus the margin between the floor and the first size, never more than the size",()=>{
 const facts={totalMegabytes:16384,flatMegabytes:1536,ceilingMegabytes:8192,completed:[] as number[],stopped:[] as number[]};
 expect(publicationSizeV1(facts).segmentMegabytes).toBe(sealedPolicyV1.promotion.verify.publication.segmentMegabytes);
 expect(publicationSizeV1({...facts,segmented:[800]}).segmentMegabytes).toBe(880);
 expect(publicationSizeV1({...facts,segmented:[300]}).segmentMegabytes).toBe(sealedPolicyV1.promotion.verify.publication.segmentFloorMegabytes);
 expect(publicationSizeV1({...facts,segmented:[2600]}).segmentMegabytes).toBe(sealedPolicyV1.promotion.verify.publication.segmentMegabytes);
 expect(publicationSizeV1({...facts,totalMegabytes:4096,segmented:[2600]}).segmentMegabytes).toBe(sealedPolicyV1.promotion.verify.publication.segmentMegabytes);
});

test("a stop teaches its footprint as it is and never multiplies: the reservation never exceeds the cap however often runs were stopped",()=>{
 let stopped:number[]=[],size=publicationSizeV1({totalMegabytes:16384,flatMegabytes:1536,ceilingMegabytes:8192,completed:[],stopped}).megabytes;
 for(let round=0;round<10;round++){stopped=[Math.floor(size*1.25),...stopped];size=publicationSizeV1({totalMegabytes:16384,flatMegabytes:1536,ceilingMegabytes:8192,completed:[],stopped}).megabytes;expect(size).toBeLessThanOrEqual(2048);}
 expect(size).toBe(2048);
});

test("the size equals a SQLite model of the same rules on every stored world",()=>{
 const database=new Database(":memory:"),rules=fixture.rules;
 database.run("create table completed(at integer,peak integer); create table stopped(at integer,peak integer)");
 const sql=`select min(max(1,min(max(coalesce((select max(peak)+min((max(peak)*${rules.marginBasisPoints}+9999)/10000,${rules.marginMaximumMegabytes}) from (select peak from completed order by at limit ${rules.windowSamples})),${fixture.flatMegabytes}),coalesce((select max(peak) from (select peak from stopped order by at limit ${rules.windowSamples})),0)),(?*${rules.capBasisPoints})/10000)),${Math.min(fixture.ceilingMegabytes,rules.boundMegabytes)}) as megabytes`;
 for(const row of fixture.sizes){
  database.run("delete from completed;delete from stopped");
  row.completed.forEach((peak,index)=>database.run("insert into completed values(?,?)",[index,peak]));
  row.stopped.forEach((peak,index)=>database.run("insert into stopped values(?,?)",[index,peak]));
  expect((database.query(sql).get(row.totalMegabytes) as{megabytes:number}).megabytes,JSON.stringify(row)).toBe(row.expect.megabytes);
 }
});

test("the stored vectors are exactly what the independent Python oracle writes from the sealed policy",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./size.py",import.meta.url)),"--check"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});
