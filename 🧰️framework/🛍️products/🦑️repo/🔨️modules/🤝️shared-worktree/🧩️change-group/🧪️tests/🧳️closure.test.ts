/** 🧳️ Closed sets and what a set may do: vectors read a second time by Python, random graphs, a catch-up of 1,188 files in memory, and releases the fold refuses.
 * @see ../🧳️closure/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {openGroupsV1,quietMillisecondsV1,releasableV1,releaseCountsV1,type GroupEventV1} from "../🟦️.ts";
import {authoredSetsV1,closedSetsV1,type ClosureEditV1} from "../🧳️closure/🟦️.ts";
import {guardBinsV1} from "../🛡️guard/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🧳️closure.json";
import versions from "./🧫️fixtures/🧳️versions.json";

const viewOf=(files:Record<string,string>)=>({text:(path:string)=>files[path]});

test("the closure fixture matches the schema and the Python reading of it",()=>{
 expect(new Ajv({strict:false}).addSchema({definitions:schema.definitions},"g").validate("g#/definitions/ClosureFixture",fixture)).toBe(true);
 expect(Bun.spawnSync(["python3",join(import.meta.dir,"🧳️closure.py")]).exitCode).toBe(0);
});

for(const row of fixture.cases)test(row.name,()=>{
 const{files,edits,maximum}=row as unknown as {files:Record<string,string>;edits:ClosureEditV1[];maximum?:number};
 const sets=closedSetsV1(edits,{view:viewOf(files),facts:typescriptFactsV1,maximum});
 expect(sets.map(set=>({members:[...set.members],missing:[...new Set(set.missing.map(problem=>problem.path))].sort()}))).toEqual(row.expected);
});

test("random graphs: every edit is in one set, a set is connected, needs only itself and earlier sets, and follows the dependencies",()=>{
 let seed=7;
 const next=(below:number):number=>{seed=(seed*48_271)%2_147_483_647;return seed%below;};
 for(let round=0;round<60;round++){
  const count=1+next(24),maximum=1+next(8),names=Array.from({length:count},(_,index)=>`${index}.ts`),needs=names.map(()=>new Set<number>());
  for(let edge=next(count*2);edge>0;edge--){const from=next(count),to=next(count);if(from!==to)needs[from]!.add(to);}
  const files=Object.fromEntries(names.map((name,index)=>[name,[...needs[index]!].map(to=>`import "./${to}.ts";\n`).join("")]));
  const sets=closedSetsV1(names.map(path=>({path})),{view:viewOf(files),facts:typescriptFactsV1,maximum});
  const at=new Map(sets.flatMap((set,set_)=>set.members.map((member,place)=>[member,[set_,place]] as const)));
  expect([at.size,sets.reduce((sum,set)=>sum+set.members.length,0)]).toEqual([count,count]);
  const reaches=(from:number,to:number,seen=new Set<number>()):boolean=>from===to||[...needs[from]!].some(step=>!seen.has(step)&&!!seen.add(step)&&reaches(step,to,seen));
  needs.forEach((targets,from)=>{for(const to of targets){
   const[fromSet,fromPlace]=at.get(`${from}.ts`)!,[toSet,toPlace]=at.get(`${to}.ts`)!;
   expect(toSet).toBeLessThanOrEqual(fromSet);
   if(!reaches(to,from)&&toSet===fromSet)expect(toPlace).toBeLessThan(fromPlace);
  }});
  const unsendable=new Set<string>();
  for(const set of sets){
   const waits=set.members.flatMap(member=>[...needs[Number.parseInt(member,10)]!].map(to=>`${to}.ts`).filter(target=>unsendable.has(target)).map(target=>({path:target,reason:`waits-for <- ${member}`})));
   const expected=[...waits,...set.members.length>maximum?[{path:set.members[0]!,reason:"too-large"}]:[]];
   expect(set.missing).toEqual(expected);
   if(expected.length>0)for(const member of set.members)unsendable.add(member);
  }
  const parent=names.map((_,index)=>index),top=(node:number):number=>parent[node]===node?node:top(parent[node]!);
  needs.forEach((targets,from)=>{for(const to of targets)parent[top(from)]=top(to);});
  sets.forEach(set=>expect(new Set(set.members.map(member=>top(Number.parseInt(member,10)))).size).toBe(1));
 }
});

test("a machine back after days with 1,188 unsent files makes several closed sets and leaves none unmarked",()=>{
 const files:Record<string,string>={},chain=(prefix:string,length:number)=>{for(let index=0;index<length;index++)files[`${prefix}/${index}.ts`]=index===0?"export {};\n":`import "./${index-1}.ts";\n`;};
 chain("long",700);for(let pack=0;pack<20;pack++)chain(`pack${pack}`,20);
 for(let index=0;index<87;index++)files[`alone/${index}.ts`]="export {};\n";
 files["broken/i.ts"]='import "./gone.ts";\n';
 const edits=Object.keys(files).map(path=>({path})),stale=new Set(edits.filter((_,index)=>index%97===0).map(edit=>edit.path));
 expect(edits.length).toBe(1188);
 const sets=closedSetsV1(edits,{view:viewOf(files),facts:typescriptFactsV1});
 const bins=guardBinsV1(sets.map(set=>({paths:set.members,missing:set.missing,stale:set.members.filter(path=>stale.has(path)).map(path=>({path,reason:"base-moved"})),quietAtMs:3000})));
 const place=new Map(bins.flatMap((bin,index)=>bin.paths.map(path=>[path,index] as const)));
 expect([place.size,bins.reduce((sum,bin)=>sum+bin.paths.length,0),bins.length>1,bins.every(bin=>bin.paths.length<=256)]).toEqual([1188,1188,true,true]);
 expect(sets.filter(set=>set.members[0]!.startsWith("long/")).map(set=>set.members.length)).toEqual([256,256,188]);
 const order=sets.flatMap(set=>set.members);
 for(let index=1;index<700;index++)expect(order.indexOf(`long/${index-1}.ts`)).toBeLessThan(order.indexOf(`long/${index}.ts`));
 for(const bin of bins){
  const marked=bin.missing.length>0||bin.stale.length>0;
  expect(marked).toBe(bin.paths.some(path=>stale.has(path)||path==="broken/i.ts"));
  expect([releasableV1({missing:bin.missing,stale:bin.stale},"unchecked"),releasableV1({missing:bin.missing,stale:bin.stale},"by-hand")]).toEqual([!marked,true]);
 }
},30_000);

const opened=(group:string,atMs:number):GroupEventV1=>({version:1,event:"group-opened",group,atMs,author:"guard",pid:1,deadlineMs:atMs+1,guard:true,members:[{path:`${group}.ts`,before:null,after:null}]});
const lacks=(group:string,atMs:number,held:"missing"|"base-moved"="missing"):GroupEventV1=>({version:1,event:"group-held",group,atMs,held,problems:[{path:"gone.ts",reason:"missing-file"}]});
const left=(group:string,atMs:number,how:"passed"|"unchecked"|"by-hand"):GroupEventV1=>({version:1,event:"group-released",group,atMs,how});

test("a release as passed or unchecked of a set that lacks a file is not applied, only one by hand",()=>{
 for(const held of ["missing","base-moved"] as const){
  const events=[opened("g",1),lacks("g",2,held)];
  for(const how of ["passed","unchecked"] as const)expect(openGroupsV1([...events,left("g",3,how)]).map(group=>group.state)).toEqual(["held"]);
  expect(openGroupsV1([...events,left("g",3,"by-hand")])).toEqual([]);
 }
 const failed:GroupEventV1={version:1,event:"group-held",group:"g",atMs:3,held:"check-unavailable",problems:[]};
 expect(openGroupsV1([opened("g",1),lacks("g",2),failed,left("g",4,"unchecked")])).toHaveLength(1);
 expect(openGroupsV1([opened("g",1),lacks("g",2),{version:1,event:"group-checked",group:"g",atMs:3},left("g",4,"unchecked")])).toEqual([]);
});

test("releases are counted per day with the share that no compile check saw, refused ones not at all",()=>{
 const day=86_400_000,events=[opened("a",0),left("a",1,"passed"),opened("b",2),left("b",3,"unchecked"),opened("c",4),lacks("c",5),left("c",6,"unchecked"),left("c",day,"by-hand"),opened("d",day+1),left("d",day+2,"unchecked")];
 expect(releaseCountsV1(events)).toEqual([{day:"1970-01-01",passed:1,unchecked:1,byHand:0,uncheckedShare:0.5},{day:"1970-01-02",passed:0,unchecked:1,byHand:1,uncheckedShare:0.5}]);
});

test("a set that touches the repo library waits longer",()=>{
 expect([quietMillisecondsV1(["a.ts"]),quietMillisecondsV1(["a.ts","🧰️framework/🛍️products/🦑️repo/x.ts"])]).toEqual([3000,60_000]);
});

test("the versions fixture matches the schema",()=>{expect(new Ajv({strict:false}).addSchema({definitions:schema.definitions},"g").validate("g#/definitions/VersionsFixture",versions)).toBe(true);});

for(const row of versions.cases)test(row.name,()=>{
 const machines=row.machines.map(machine=>({origin:machine.origin,view:viewOf(machine.files as unknown as Record<string,string>),edits:machine.edits}));
 const found=authoredSetsV1(machines,row.puts,{facts:typescriptFactsV1});
 expect({sets:found.sets.map(set=>({origin:set.origin,members:[...set.members],missing:set.missing.map(problem=>problem.path)})),rivals:found.rivals}).toEqual(row.expected);
});
