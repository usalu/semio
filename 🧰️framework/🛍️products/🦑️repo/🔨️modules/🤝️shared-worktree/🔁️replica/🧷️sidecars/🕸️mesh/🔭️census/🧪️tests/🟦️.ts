/** 🔭️ Contract: the disk census sizes folders by allocated blocks without following a link or crossing a device, spends its budget in slices and resumes from the kept state until every folder is finished; the vectors of the JSON fixture are language-agnostic and the Python oracle plays the same fixture.
 * @see ../🟨️.mjs
 * @see ./🐍️oracle/🐍️.py */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{censusBlockedV1,censusLabelV1,censusMergeV1,censusPortsV1,censusReportV1,censusRunV1,censusSnapshotDatesV1,censusStepV1,censusUnitsV1,censusWalkV1}from"../🟨️.mjs";
import type{CensusPortsV1,CensusStateV1}from"../🟨️.d.mts";
import{meshCollectV1,meshPolicyV1,meshSchemaV1}from"../../🟨️.mjs";
import{compileJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

const here=import.meta.dirname,scratch:string[]=[],policy=vectors.policy as never;
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"census-"));scratch.push(path);return path;};
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const build=()=>{
 const root=temporary();
 for(const row of vectors.tree){
  const path=join(root,row.path);
  if("link"in row){mkdirSync(dirname(path),{recursive:true});symlinkSync(row.link as string,path);}
  else if(row.path.endsWith("/"))mkdirSync(path,{recursive:true});
  else{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc((row as {size:number}).size,7));}
 }
 return root;
};
const run=(root:string,extra:Partial<CensusPortsV1>={})=>{
 const ports={...censusPortsV1({snapshots:{command:"tmutil",mount:"/"},snapshotMilliseconds:1000} as never,{HOME:root}),snapshots:()=>({state:"ok" as const,dates:[]}),...extra};
 const units=censusUnitsV1(policy,ports.bases,path=>ports.list(path)?.map(item=>item.name)??null);
 const state=censusStepV1({budgetMilliseconds:60_000,sliceMilliseconds:60_000,firstSliceMilliseconds:60_000,maximumPending:100} as never,censusMergeV1(policy,undefined,units,ports.now()),ports);
 return {units,state,ports};
};

test("the folders, sizes, labels, report and merge play the shared vectors",()=>{
 const root=build(),{units,state}=run(root);
 expect(units.map(unit=>unit.id).sort()).toEqual([...vectors.units].sort());
 const report=censusReportV1(policy,state,vectors.report.usedBytes);
 expect(report.complete).toBe(vectors.report.complete);
 expect(report.count).toBe(vectors.report.count);
 expect(report.accountedBytes).toBeGreaterThanOrEqual(vectors.report.accountedBytes);
 expect(report.groups.map(row=>row.group).slice(0,2).sort()).toEqual(vectors.report.groups);
 expect(report.rows.length).toBe(vectors.rows.length);
 for(const [index,want] of vectors.rows.entries()){
  const got=report.rows[index];
  expect({id:got.id,files:got.files,state:got.state,label:got.label},want.id).toEqual({id:want.id,files:want.files,state:want.state,label:want.label});
  expect(got.bytes).toBeGreaterThanOrEqual(want.bytes);
 }
 for(const row of vectors.merge){
  const got=censusMergeV1(policy,row.state,row.units.map(id=>({id,group:"home",path:id,rel:id})),row.nowMs);
  expect(Object.keys(got.units),row.name).toEqual(row.expect.ids);
  expect(Object.fromEntries(Object.entries(got.units).map(([id,unit])=>[id,unit.done])),row.name).toEqual(row.expect.done);
  expect(got.startedMs,row.name).toBe(row.expect.startedMs);
 }
 for(const row of vectors.snapshots)expect(censusSnapshotDatesV1(row.text),row.text).toEqual(row.expect);
 expect(censusLabelV1(policy,"home","x/y")).toEqual({en:"Home folder: y",de:"Home-Ordner: y"});
});

test("the Python oracle plays the same fixture without a mismatch",()=>{
 const ran=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(ran.stdout.trim()).toBe("");
 expect(ran.status).toBe(0);
});

test("a link is counted once and never followed, so a loop through it ends",()=>{
 const root=build(),{state}=run(root);
 expect(state.units["home:docs"].files).toBe(3);
 expect(state.units["home:docs"].done).toBe(true);
});

test("a directory on another device is not entered",()=>{
 const root=build(),real=censusPortsV1({snapshots:{command:"tmutil",mount:"/"},snapshotMilliseconds:1000} as never,{HOME:root});
 const {state}=run(root,{lstat:path=>{const info=real.lstat(path);return info!==null&&path.endsWith(join("docs","sub"))?{...info,dev:info.dev+1}:info;}});
 expect(state.units["home:docs"].files).toBe(2);
});

test("a folder that does not finish in its slice is resumed from the kept stack until it is done",()=>{
 const root=build();let clock=0;
 const ports={...censusPortsV1({snapshots:{command:"tmutil",mount:"/"},snapshotMilliseconds:1000} as never,{HOME:root}),now:()=>clock,snapshots:()=>({state:"ok" as const,dates:[]})};
 const slow={...ports,list:(path:string)=>{clock+=10;return censusPortsV1({} as never,{HOME:root}).list(path);}};
 const units=censusUnitsV1(policy,ports.bases,path=>ports.list(path)?.map(item=>item.name)??null);
 let state:CensusStateV1=censusMergeV1(policy,undefined,units,0),rounds=0;
 const small={budgetMilliseconds:15,sliceMilliseconds:15,firstSliceMilliseconds:15,maximumPending:100} as never;
 while(Object.values(state.units).some(unit=>!unit.done)&&rounds<200){state=censusStepV1(small,censusMergeV1(policy,JSON.parse(JSON.stringify(state)),units,clock),slow);rounds++;}
 const whole=run(root).state;
 expect(rounds).toBeGreaterThan(1);
 expect(Object.fromEntries(Object.entries(state.units).map(([id,unit])=>[id,[unit.bytes,unit.files]]))).toEqual(Object.fromEntries(Object.entries(whole.units).map(([id,unit])=>[id,[unit.bytes,unit.files]])));
 const one=censusWalkV1({maximumPending:1} as never,{...whole.units["home:docs"],done:false,stack:null,bytes:0,files:0,dropped:0},Infinity,ports);
 expect(one.dropped).toBeGreaterThanOrEqual(0);
});

test("an unreadable folder is reported as such and the census still completes",()=>{
 const root=build(),real=censusPortsV1({snapshots:{command:"tmutil",mount:"/"},snapshotMilliseconds:1000} as never,{HOME:root});
 const {state}=run(root,{list:path=>path.endsWith("Logs")?null:real.list(path)});
 const report=censusReportV1(policy,state,null);
 expect(report.complete).toBe(true);
 expect(report.unaccountedBytes).toBeNull();
 expect(report.rows.every(row=>row.state!=="partial")).toBe(true);
});

test("a call of the gate collect carries the census, validated by the mesh schema, and a second call finishes what the first left",()=>{
 const home=temporary(),directory=temporary();mkdirSync(join(home,"Library","Caches"),{recursive:true});writeFileSync(join(home,"Library","Caches","x"),Buffer.alloc(8192,1));writeFileSync(join(home,"f"),Buffer.alloc(8192,1));
 const environment={HOME:home,TMPDIR:join(home,"tmp")},first=meshCollectV1(directory,"macos",environment,0,Date.now(),{free:()=>100*2**30}) as {census:{complete:boolean;rows:{id:string}[];notice:{en:string;de:string}}};
 expect(first.census.complete).toBe(true);
 expect(first.census.rows.map(row=>row.id)).toContain("library:Library/Caches");
 expect(first.census.notice.en).toContain("complete");
 expect(first.census.notice.de).toContain("vollständig");
 const check=compileJsonSchemaSubset({$ref:"#/definitions/CollectResult"},meshSchemaV1).validate(first);
 expect(check).toEqual([]);
 expect(meshPolicyV1.disk.census.budgetMilliseconds).toBeLessThanOrEqual(20_000);
});

test("a walk that had to be killed marks the folder in progress as blocked with the directory it stuck in, and the census finishes without it",()=>{
 const memory=new Map<string,unknown>(),unit=(done:boolean)=>({group:"home",path:"/h/x",rel:"x",bytes:7,files:1,unreadable:0,dropped:0,done,stack:done?null:["/h/x/y"],device:1});
 const ports={...censusPortsV1({snapshots:{command:"tmutil",mount:"/"},snapshotMilliseconds:1000} as never,{HOME:"/h"}),read:(file:string)=>memory.get(file),write:(file:string,value:unknown)=>{memory.set(file,value);},snapshots:()=>({state:"unavailable" as const,dates:[]}),walk:()=>{memory.set("/m/census.json",{version:1,startedMs:0,updatedMs:0,current:"home:x",units:{"home:x":unit(false),"home:y":unit(true)}});memory.set("/m/census.at",{where:"/h/x/y",atMs:1});return {killed:true};}};
 const report=censusRunV1("/m",{stateFile:"census.json",maximumRows:5,groups:vectors.policy.groups,labels:{}} as never,ports as never,null)!;
 expect(report.complete).toBe(true);
 expect(report.rows.find(row=>row.id==="home:x")).toMatchObject({state:"blocked",blocked:"/h/x/y"});
 expect((memory.get("/m/census.json") as {current?:string}).current).toBeUndefined();
 expect(censusBlockedV1({version:1,startedMs:0,updatedMs:0,units:{a:unit(true)},current:"a"},"/q").units.a.blocked).toBeUndefined();
 expect(censusRunV1("/m",{stateFile:"nothing.json"} as never,{...ports,read:()=>undefined} as never,null,false)).toBeUndefined();
});
