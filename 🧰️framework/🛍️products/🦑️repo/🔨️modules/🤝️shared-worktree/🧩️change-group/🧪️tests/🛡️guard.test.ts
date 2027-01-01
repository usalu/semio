/** 🧪️ The guard holds only what is incomplete, lets it go when the other half is there, and gives up after the hold time.
 * @see ../🛡️guard/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {appendConflictEventV1,conflictedV1,openConflictsV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {GroupRefusalV1,groupEventsV1,heldLineV1,openGroupsV1,publishGroupV1,recoverGroupsV1,releaseGroupV1} from "../🟦️.ts";
import {recoverHoldsV1} from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📮️spool/🟦️.ts";
import Ajv from "ajv";
import groupSchema from "../🧬️schema/🔣️.json";
import scope from "./🧫️fixtures/🔭️scope.json";
import {guardBudgetedTurnV1,guardJournalV1,guardSharedV1,guardLogPathV1,GUARD_SWITCH_PATH_V1,guardHoldsV1,guardMachineV1,guardWindowV1,guardStateV1,guardTurnV1,runGuardV1} from "../🛡️guard/🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-guard-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const at=(milliseconds:number)=>({now:()=>milliseconds,holds:true});
const seen=(notices:readonly {event:string;path:string;missing:readonly string[]}[])=>notices.map(notice=>[notice.event,notice.path,notice.missing]);
const switchOn=(root:string):void=>write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:["*"]}));

test("an importer waits for its module and an unrelated file leaves after the quiet time",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/i.ts",'import {x} from "./m.ts";\nexport const y=x;\n');write(root,"a/other.ts","export const z=1;\n");
 expect(guardTurnV1(root,state,["a/i.ts","a/other.ts"],typescriptFactsV1,at(1000))).toEqual([]);
 expect([conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/other.ts")]).toEqual([true,true]);
 expect(seen(guardTurnV1(root,state,[],typescriptFactsV1,at(4000)))).toEqual([["held","a/i.ts",["a/m.ts"]]]);
 expect([conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/other.ts")]).toEqual([true,false]);
 write(root,"a/m.ts","export const x=1;\n");
 expect(guardTurnV1(root,state,["a/m.ts"],typescriptFactsV1,at(5000))).toEqual([]);
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(8000)).map(notice=>[notice.event,notice.members])).toEqual([["completed",2]]);
 expect([conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/m.ts")]).toEqual([false,false]);
});

test("a missing export, a crate member and a module path hold their file",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/m.ts","export const x=1;\n");write(root,"a/i.ts",'import {x,later} from "./m.ts";\n');
 write(root,"w/Cargo.toml",'[workspace]\nmembers=["new"]\n');write(root,"r/lib.rs",'#[path="part.rs"]\nmod part;\n');
 guardTurnV1(root,state,["a/i.ts","w/Cargo.toml","r/lib.rs"],typescriptFactsV1,at(1000));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(4000)).map(notice=>notice.path).sort()).toEqual(["a/i.ts","r/lib.rs","w/Cargo.toml"]);
});

test("an incomplete set stays however long it takes, is announced at once and after 15 minutes, and leaves only by hand",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./gone.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(4000)).map(notice=>notice.event)).toEqual(["held"]);
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(904_000)).map(notice=>notice.event)).toEqual(["still-held"]);
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(90_000_000))).toEqual([]);
 expect(recoverGroupsV1(root,{now:()=>90_000_000,alive:()=>false})).toEqual([]);
 const[set]=openGroupsV1(groupEventsV1(root));
 for(const how of ["passed","unchecked"] as const)expect(()=>releaseGroupV1(root,set!,"group-released",{how})).toThrow(GroupRefusalV1);
 expect(conflictedV1(root,"i.ts")).toBe(true);
 releaseGroupV1(root,set!,"group-released",{how:"by-hand",reason:"test"});
 expect(conflictedV1(root,"i.ts")).toBe(false);
});

test("a published group takes over a path the guard holds",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 expect(publishGroupV1(root,[{path:"i.ts",after:new TextEncoder().encode('import "./m.ts";\n')},{path:"m.ts",after:new TextEncoder().encode("export {};\n")}],{author:"test"}).outcome).toBe("published");
 expect([conflictedV1(root,"i.ts"),openGroupsV1(groupEventsV1(root))]).toEqual([false,[]]);
});

test("the running guard holds a saved importer within a second and frees it when the module appears",async()=>{
 const root=temp(),stop=new AbortController(),events:string[]=[];
 mkdirSync(join(root,"a"),{recursive:true});switchOn(root);
 const run=runGuardV1(root,typescriptFactsV1,stop.signal,notice=>events.push(notice.event));
 const until=async(done:()=>boolean):Promise<number>=>{const start=Date.now();while(!done()){if(Date.now()-start>10_000)throw new Error(`timed out: ${events.join()}`);await Bun.sleep(10);}return Date.now()-start;};
 try{
  await Bun.sleep(300);
  write(root,"a/i.ts",'import "./m.ts";\n');
  expect(await until(()=>conflictedV1(root,"a/i.ts"))).toBeLessThan(1500);
  await until(()=>events.includes("held"));
  write(root,"a/m.ts","export {};\n");
  await until(()=>events.includes("completed"));
  expect(existsSync(join(root,".cache","f","hints"))).toBe(true);
 }finally{stop.abort();await run;}
},30_000);

test("an unsent file counts as missing",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');write(root,"m.ts","export {};\n");
 write(root,".cache/f/held-puts.json",JSON.stringify({version:1,count:1,reasons:{history:1},paths:["m.ts"]}));
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(4000)).map(notice=>notice.event)).toEqual(["held"]);
});

test("an observing machine logs what it would hold and holds nothing",()=>{
 const root=temp(),state=guardStateV1(),observe=(milliseconds:number)=>({now:()=>milliseconds,holds:false});
 write(root,"i.ts",'import "./m.ts";\n');
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,observe(1000))).toEqual([]);
 expect(guardTurnV1(root,state,[],typescriptFactsV1,observe(4000)).map(notice=>notice.event)).toEqual(["would-hold"]);
 expect([conflictedV1(root,"i.ts"),existsSync(join(root,".cache","f","conflicts"))]).toEqual([false,false]);
 write(root,"m.ts","export {};\n");
 guardTurnV1(root,state,["m.ts"],typescriptFactsV1,observe(5000));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,observe(8000)).map(notice=>[notice.event,notice.heldMs])).toEqual([["would-complete",4000]]);
 expect(readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8").trim().split("\n")).toHaveLength(2);
});

test("the switch names who holds, and turning it to observe ends the holds of complete sets only",()=>{
 const root=temp(),state=guardStateV1(),now=(milliseconds:number)=>({now:()=>milliseconds});
 expect(guardMachineV1("semio-g1-m21.fritz.box")).toBe("g1-m21");
 expect(guardHoldsV1(root,"g1-m21")).toBe(false);
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:[guardMachineV1()]}));
 expect([guardHoldsV1(root),guardHoldsV1(root,"elsewhere")]).toEqual([true,false]);
 write(root,"i.ts",'import "./m.ts";\n');write(root,"ok.ts","export {};\n");
 guardTurnV1(root,state,["i.ts","ok.ts"],typescriptFactsV1,now(1000));
 expect([conflictedV1(root,"i.ts"),conflictedV1(root,"ok.ts")]).toEqual([true,true]);
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"observe",machines:[guardMachineV1()]}));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,now(2000)).map(notice=>[notice.event,notice.path])).toEqual([["switched","ok.ts"]]);
 expect([conflictedV1(root,"i.ts"),conflictedV1(root,"ok.ts")]).toEqual([true,false]);
});

test("a path with an open row of another reason is never touched",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 appendConflictEventV1(root,{event:"conflict-detected",path:"i.ts",hlc:"9-000000-x",sha256:"0".repeat(64),base:null,local:null,reason:"diverged",held:true,atMs:2});
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000))).toEqual([]);
 expect(conflictedV1(root,"i.ts")).toBe(true);
});

test("a foreign row that a group covered is open again after the release",()=>{
 const root=temp();
 write(root,"a.ts","export {};\n");
 appendConflictEventV1(root,{event:"conflict-detected",path:"a.ts",hlc:"9-000000-x",sha256:"0".repeat(64),base:null,local:null,reason:"set",held:false,atMs:2});
 expect(publishGroupV1(root,[{path:"a.ts",after:new TextEncoder().encode("export const b=1;\n")}],{author:"test"}).outcome).toBe("published");
 expect(openConflictsV1(root).get("a.ts")?.reason).toBe("set");
});

test("anybody's recovery finishes a dead guard's complete set and leaves the incomplete one held",()=>{
 const root=temp();
 write(root,"i.ts",'import "./m.ts";\n');write(root,"ok.ts","export {};\n");
 guardTurnV1(root,guardStateV1(),["i.ts","ok.ts"],typescriptFactsV1,{now:()=>1000,holds:true,pid:999_999_999});
 expect(recoverGroupsV1(root,{now:()=>2000}).map(row=>row.action)).toEqual(["finished"]);
 expect([conflictedV1(root,"i.ts"),conflictedV1(root,"ok.ts")]).toEqual([true,false]);
});

test("a row of another reason on a held path stays open and the set stays held",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 appendConflictEventV1(root,{event:"conflict-detected",path:"i.ts",hlc:"9-000000-x",sha256:"0".repeat(64),base:null,local:null,reason:"diverged",held:true,atMs:2});
 guardTurnV1(root,state,[],typescriptFactsV1,at(4000));
 expect([openConflictsV1(root).get("i.ts")?.hlc,openGroupsV1(groupEventsV1(root)).map(group=>group.state)]).toEqual(["9-000000-x",["held"]]);
});

test("the spool role frees a dead guard's complete set without importing the guard",async()=>{
 const root=temp(),lines:string[]=[];
 write(root,"ok.ts","export {};\n");
 guardTurnV1(root,guardStateV1(),["ok.ts"],typescriptFactsV1,{now:()=>Date.now(),holds:true,pid:999_999_999});
 await recoverHoldsV1({root,write:line=>{lines.push(line);}});
 expect([conflictedV1(root,"ok.ts"),lines.length]).toEqual([false,1]);
});

test("the held files of the guard make one line in either language",()=>{
 const root=temp(),state=guardStateV1();
 expect(heldLineV1(root,"en")).toBeUndefined();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 guardTurnV1(root,state,[],typescriptFactsV1,at(4000));
 expect([heldLineV1(root,"en")?.startsWith("1 file(s) wait"),heldLineV1(root,"de")?.startsWith("1 Datei(en) warten")]).toEqual([true,true]);
});

test("a window row says how many changes were seen and what they cost",()=>{
 const root=temp();
 guardWindowV1(root,{changes:3,cpuMs:12,windowMs:60_000,holds:false},5);
 expect(JSON.parse(readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8"))).toEqual({version:1,atMs:5,event:"window",changes:3,cpuMs:12,windowMs:60_000,holds:false,openPaths:0});
});

test("a wave of changes parses no more than the limit of its window and loses no file",()=>{
 const root=temp(),state=guardStateV1(),names=Array.from({length:40},(_,index)=>`w/${index}.ts`);
 for(const name of names)write(root,name,'import "./gone.ts";\n');
 let cpu=0;
 const turn=guardBudgetedTurnV1(root,state,names,typescriptFactsV1,()=>{const before=cpu;cpu+=500;return before;},{now:()=>1000,holds:false});
 expect([turn.notices.length,turn.deferred]).toEqual([0,40]);
 expect(guardTurnV1(root,state,[],typescriptFactsV1,{now:()=>4000,holds:false}).map(notice=>[notice.event,notice.members])).toEqual([["would-hold",40]]);
});

test("a name that is only built on each machine is nothing a change can bring",()=>{
 const root=temp();write(root,".gitignore","**/🤖️generated/\n");
 write(root,"a/i.ts",'import "./🤖️generated/out.ts";\n');
 expect(guardTurnV1(root,guardStateV1(),["a/i.ts"],typescriptFactsV1,at(1000))).toEqual([]);
});

const fits=(name:string,value:unknown):boolean=>new Ajv({strict:false}).addSchema({definitions:groupSchema.definitions},"g").validate(`g#/definitions/${name}`,value);

test("the scope fixture matches the schema",()=>{expect(fits("GuardScopeFixture",scope)).toBe(true);});

for(const row of scope.cases)test(row.name,()=>{
 const root=temp(),state=guardStateV1(),verdicts=(row as {received?:Record<string,boolean|null>}).received??{};
 write(root,".gitignore",scope.ignore);
 for(const [path,text] of Object.entries(row.files as unknown as Record<string,string>))write(root,path,text);
 const asked:string[][]=[];
 const received=(path:string,sha256:string):boolean|undefined=>{asked.push([path,sha256]);const verdict=verdicts[path];return verdict===null?undefined:verdict??false;};
 guardTurnV1(root,state,row.changed,typescriptFactsV1,{now:()=>1000,holds:false,received});
 const notices=guardTurnV1(root,state,[],typescriptFactsV1,{now:()=>4000,holds:false,received});
 expect(notices.map(notice=>[notice.path,notice.missing])).toEqual(row.expected as unknown as [string,readonly string[]][]);
 const counts=(row as {counts?:{received:number;unindexed:number}}).counts;
 if(counts!==undefined)expect(state.seen).toEqual(counts);
 for(const [path,sha256] of asked)expect(sha256).toBe(createHash("sha256").update(readFileSync(join(root,path!))).digest("hex"));
});

test("the shared rule follows the ignore text as it changes",()=>{
 const root=temp();
 expect(guardSharedV1(root)("a/out/x.ts")).toBe(true);
 write(root,".gitignore","out\n");
 expect(guardSharedV1(root)("a/out/x.ts")).toBe(false);
});

test("what another origin published first counts as received, whoever holds it, and an index that is behind says nothing",async()=>{
 const put=(origin:string,sha256:string)=>({origin,sha256}),histories:Record<string,{origin:string;sha256:string}[]>={"a.ts":[put("g1-m07","1".repeat(64))],"b.ts":[put("g1-m21","1".repeat(64)),put("g1-m07","1".repeat(64))]};
 let complete=false;
 const journal=guardJournalV1({refresh:async()=>({complete}),history:path=>histories[path]??[]},"g1-m21");
 expect([journal.received("a.ts","1".repeat(64)),journal.received("b.ts","1".repeat(64)),journal.received("a.ts","2".repeat(64))]).toEqual([true,false,undefined]);
 complete=true;await journal.refresh();
 expect(journal.received("a.ts","2".repeat(64))).toBe(false);
});

test("the running guard refreshes its index before a turn, leaves received files alone and counts them in the window row",async()=>{
 const root=temp(),stop=new AbortController(),events:string[]=[];
 mkdirSync(join(root,"a"),{recursive:true});
 let refreshed=0;
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"observe",machines:["*"]}));
 const run=runGuardV1(root,typescriptFactsV1,stop.signal,notice=>events.push(`${notice.event} ${notice.path}`),{refresh:async()=>{refreshed++;},received:path=>path==="a/theirs.ts"});
 await Bun.sleep(300);
 write(root,"a/theirs.ts",'import "./gone.ts";\n');await Bun.sleep(200);write(root,"a/mine.ts",'import "./gone.ts";\n');
 const start=Date.now();while(!events.includes("would-hold a/mine.ts")){if(Date.now()-start>10_000)throw new Error(events.join());await Bun.sleep(10);}
 await Bun.sleep(300);stop.abort();await run;
 expect([events,refreshed>0]).toEqual([["would-hold a/mine.ts"],true]);
},30_000);

test("a window row with the received and unindexed counts matches the schema",()=>{
 const root=temp();
 guardWindowV1(root,{changes:3,received:2,unindexed:1,indexCpuMs:4,cpuMs:12,windowMs:60_000,holds:false},5);
 expect(fits("GuardWindow",JSON.parse(readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8")))).toBe(true);
});

test("the Python reading of the scope fixture agrees",()=>{
 expect(Bun.spawnSync(["python3",join(import.meta.dir,"🔭️scope.py")]).exitCode).toBe(0);
});

test("a machine is named by its fleet origin, whatever its host is called, so the switch and the log mean the same machine",()=>{
 expect(guardMachineV1(undefined,"g1-m18")).toBe("g1-m18");
 expect(guardMachineV1("uelis-mini-4.local")).toBe("uelis-mini-4");
 const before=process.env.SEMIO_FLEET_ORIGIN,root=temp();
 process.env.SEMIO_FLEET_ORIGIN="g1-m18";
 try{
  write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:["g1-m18"]}));
  expect(guardHoldsV1(root)).toBe(true);
  guardWindowV1(root,{changes:0,cpuMs:0,windowMs:1,holds:true},1);
  expect(existsSync(join(root,guardLogPathV1("g1-m18")))).toBe(true);
 }finally{if(before===undefined)delete process.env.SEMIO_FLEET_ORIGIN;else process.env.SEMIO_FLEET_ORIGIN=before;}
});

test("an importer and its new module leave as one set and nothing is announced",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/i.ts",'import "./m.ts";\n');write(root,"a/m.ts","export {};\n");
 guardTurnV1(root,state,["a/i.ts","a/m.ts"],typescriptFactsV1,at(1000));
 expect(openGroupsV1(groupEventsV1(root)).map(group=>group.members.map(row=>row.path))).toEqual([["a/m.ts","a/i.ts"]]);
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(4000))).toEqual([]);
 expect(groupEventsV1(root).flatMap(event=>event.event==="group-released"?[event.how]:[])).toEqual(["unchecked"]);
});

test("a received version of a held file holds the whole set until it is released by hand, and the own version is kept",()=>{
 const root=temp(),state=guardStateV1(),own='import "./m.ts";\n';
 write(root,"i.ts",own);write(root,"m.ts","export {};\n");
 guardTurnV1(root,state,["i.ts","m.ts"],typescriptFactsV1,at(1000));
 write(root,"i.ts","export const theirs=1;\n");
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,{...at(2000),received:(path:string)=>path==="i.ts"}).map(notice=>notice.event)).toEqual(["displaced"]);
 guardTurnV1(root,state,[],typescriptFactsV1,at(90_000_000));
 const held=openGroupsV1(groupEventsV1(root));
 expect([held.map(group=>[group.held,group.members.length]),conflictedV1(root,"m.ts")]).toEqual([[["base-moved",2]],true]);
 expect(()=>releaseGroupV1(root,held[0]!,"group-released",{how:"unchecked"})).toThrow(GroupRefusalV1);
 releaseGroupV1(root,held[0]!,"group-released",{how:"by-hand",reason:"test"});
 expect(readFileSync(join(root,".cache","f","groups","kept",held[0]!.group,"i.ts"),"utf8")).toBe(own);
});

test("a kill between the log and the hold leaves the set held for the next guard",()=>{
 const root=temp(),module=join(import.meta.dir,"..","🛡️guard","🟦️.ts"),facts=join(import.meta.dir,"..","..","🧩️missing-half","🔌️adapters","🟦️.ts");
 write(root,"i.ts",'import "./m.ts";\n');
 const child=Bun.spawnSync([process.execPath,"-e",`const {guardStateV1,guardTurnV1}=await import(${JSON.stringify(module)});const {typescriptFactsV1}=await import(${JSON.stringify(facts)});guardTurnV1(${JSON.stringify(root)},guardStateV1(),["i.ts"],typescriptFactsV1,{now:()=>1000,holds:true,step:name=>{if(name==="held")process.kill(process.pid,"SIGKILL");}});`]);
 expect(child.signalCode).toBe("SIGKILL");
 expect(recoverGroupsV1(root,{now:()=>90_000_000})).toEqual([]);
 expect([conflictedV1(root,"i.ts"),openGroupsV1(groupEventsV1(root))[0]?.members.map(row=>row.path)]).toEqual([true,["i.ts"]]);
});
