/** 🧪️ The guard holds only what is incomplete, lets it go when the other half is there, and gives up after the hold time.
 * @see ../🛡️guard/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {appendConflictEventV1,conflictedV1,openConflictsV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {heldLineV1,publishGroupV1,recoverGroupsV1} from "../🟦️.ts";
import {recoverHoldsV1} from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📮️spool/🟦️.ts";
import {guardBudgetedTurnV1,guardLogPathV1,GUARD_SWITCH_PATH_V1,guardHoldsV1,guardMachineV1,guardWindowV1,guardStateV1,guardTurnV1,runGuardV1} from "../🛡️guard/🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"group-guard-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const at=(milliseconds:number)=>({now:()=>milliseconds,holds:true});
const switchOn=(root:string):void=>write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:["*"]}));

test("an importer waits for its module and nothing else waits",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/i.ts",'import {x} from "./m.ts";\nexport const y=x;\n');write(root,"a/other.ts","export const z=1;\n");
 expect(guardTurnV1(root,state,["a/i.ts","a/other.ts"],typescriptFactsV1,at(1000)).map(notice=>[notice.event,notice.path,notice.missing])).toEqual([["held","a/i.ts",["a/m.ts"]]]);
 expect([conflictedV1(root,"a/i.ts"),conflictedV1(root,"a/other.ts")]).toEqual([true,false]);
 write(root,"a/m.ts","export const x=1;\n");
 expect(guardTurnV1(root,state,["a/m.ts"],typescriptFactsV1,at(2000)).map(notice=>notice.event)).toEqual(["completed"]);
 expect(conflictedV1(root,"a/i.ts")).toBe(false);
});

test("a missing export, a crate member and a module path hold their file",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"a/m.ts","export const x=1;\n");write(root,"a/i.ts",'import {x,later} from "./m.ts";\n');
 write(root,"w/Cargo.toml",'[workspace]\nmembers=["new"]\n');write(root,"r/lib.rs",'#[path="part.rs"]\nmod part;\n');
 expect(guardTurnV1(root,state,["a/i.ts","w/Cargo.toml","r/lib.rs"],typescriptFactsV1,at(1000)).map(notice=>notice.path)).toEqual(["a/i.ts","w/Cargo.toml","r/lib.rs"]);
});

test("after the hold time the file leaves, is reported, and is not held again until it was complete",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./gone.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(901_000)).map(notice=>notice.event)).toEqual(["gave-up"]);
 expect(conflictedV1(root,"i.ts")).toBe(false);
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(902_000))).toEqual([]);
});

test("a group takes over a path the guard holds",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 expect(publishGroupV1(root,[{path:"i.ts",after:new TextEncoder().encode('import "./m.ts";\n')},{path:"m.ts",after:new TextEncoder().encode("export {};\n")}],{author:"test"}).outcome).toBe("published");
 expect(conflictedV1(root,"i.ts")).toBe(false);
});

test("the running guard holds a saved importer within a second and frees it when the module appears",async()=>{
 const root=temp(),stop=new AbortController(),events:string[]=[];
 mkdirSync(join(root,"a"),{recursive:true});switchOn(root);
 const run=runGuardV1(root,typescriptFactsV1,stop.signal,notice=>events.push(`${notice.event} ${notice.path}`));
 const until=async(done:()=>boolean):Promise<number>=>{const start=Date.now();while(!done()){if(Date.now()-start>10_000)throw new Error(`timed out: ${events.join()}`);await Bun.sleep(10);}return Date.now()-start;};
 await Bun.sleep(300);
 write(root,"a/i.ts",'import "./m.ts";\n');
 expect(await until(()=>conflictedV1(root,"a/i.ts"))).toBeLessThan(1500);
 write(root,"a/m.ts","export {};\n");
 await until(()=>events.includes("completed a/i.ts"));
 stop.abort();await run;
 expect(existsSync(join(root,".cache","f","hints"))).toBe(true);
},30_000);

test("an unsent file counts as missing",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');write(root,"m.ts","export {};\n");
 write(root,".cache/f/held-puts.json",JSON.stringify({version:1,count:1,reasons:{history:1},paths:["m.ts"]}));
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000)).map(notice=>notice.event)).toEqual(["held"]);
});

test("an observing machine logs what it would hold and holds nothing",()=>{
 const root=temp(),state=guardStateV1(),observe=(milliseconds:number)=>({now:()=>milliseconds,holds:false});
 write(root,"i.ts",'import "./m.ts";\n');
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,observe(1000)).map(notice=>notice.event)).toEqual(["would-hold"]);
 expect([conflictedV1(root,"i.ts"),existsSync(join(root,".cache","f","conflicts"))]).toEqual([false,false]);
 write(root,"m.ts","export {};\n");
 expect(guardTurnV1(root,state,["m.ts"],typescriptFactsV1,observe(4000)).map(notice=>[notice.event,notice.heldMs])).toEqual([["would-complete",3000]]);
 expect(readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8").trim().split("\n")).toHaveLength(2);
});

test("the switch names who holds, and turning it to observe ends every hold",()=>{
 const root=temp(),state=guardStateV1(),now=(milliseconds:number)=>({now:()=>milliseconds});
 expect(guardMachineV1("semio-g1-m21.fritz.box")).toBe("g1-m21");
 expect(guardHoldsV1(root,"g1-m21")).toBe(false);
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:[guardMachineV1()]}));
 expect([guardHoldsV1(root),guardHoldsV1(root,"elsewhere")]).toEqual([true,false]);
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,now(1000));
 expect(conflictedV1(root,"i.ts")).toBe(true);
 write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"observe",machines:[guardMachineV1()]}));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,now(2000)).map(notice=>notice.event)).toEqual(["switched"]);
 expect(conflictedV1(root,"i.ts")).toBe(false);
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

test("a dead guard's holds are released by anybody's recovery",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,{now:()=>1000,holds:true,pid:999_999_999});
 expect(conflictedV1(root,"i.ts")).toBe(true);
 expect(recoverGroupsV1(root,{now:()=>2000}).map(row=>row.action)).toEqual(["finished"]);
 expect(conflictedV1(root,"i.ts")).toBe(false);
});

test("a row of another reason on a held path ends the guard's hold and stays open",()=>{
 const root=temp(),state=guardStateV1();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(1000));
 appendConflictEventV1(root,{event:"conflict-detected",path:"i.ts",hlc:"9-000000-x",sha256:"0".repeat(64),base:null,local:null,reason:"diverged",held:true,atMs:2});
 expect(guardTurnV1(root,state,["i.ts"],typescriptFactsV1,at(2000)).map(notice=>notice.event)).toEqual(["displaced"]);
 expect(openConflictsV1(root).get("i.ts")?.hlc).toBe("9-000000-x");
});

test("the spool role frees the holds of a dead guard without importing the guard",async()=>{
 const root=temp(),lines:string[]=[];
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,guardStateV1(),["i.ts"],typescriptFactsV1,{now:()=>Date.now(),holds:true,pid:999_999_999});
 await recoverHoldsV1({root,write:line=>{lines.push(line);}});
 expect([conflictedV1(root,"i.ts"),lines.length]).toEqual([false,1]);
});

test("the held files of the guard make one line in either language",()=>{
 const root=temp();
 expect(heldLineV1(root,"en")).toBeUndefined();
 write(root,"i.ts",'import "./m.ts";\n');
 guardTurnV1(root,guardStateV1(),["i.ts"],typescriptFactsV1,at(1000));
 expect([heldLineV1(root,"en")?.startsWith("1 file(s) wait"),heldLineV1(root,"de")?.startsWith("1 Datei(en) warten")]).toEqual([true,true]);
});

test("a window row says how many changes were seen and what they cost",()=>{
 const root=temp();
 guardWindowV1(root,{changes:3,cpuMs:12,windowMs:60_000,holds:false},5);
 expect(JSON.parse(readFileSync(join(root,guardLogPathV1(guardMachineV1())),"utf8"))).toEqual({version:1,atMs:5,event:"window",changes:3,cpuMs:12,windowMs:60_000,holds:false,openPaths:0});
});

test("a wave of changes costs no more than the limit of its window and the rest is counted",()=>{
 const root=temp(),names=Array.from({length:40},(_,index)=>`w/${index}.ts`);
 for(const name of names)write(root,name,'import "./gone.ts";\n');
 let cpu=0;
 const turn=guardBudgetedTurnV1(root,guardStateV1(),names,typescriptFactsV1,()=>{const before=cpu;cpu+=500;return before;},{now:()=>1000,holds:false});
 expect([turn.notices.length,turn.skipped]).toEqual([24,16]);
});

test("a name that is only built on each machine is nothing a change can bring",()=>{
 const root=temp();
 write(root,"a/i.ts",'import "./🤖️generated/out.ts";\n');
 expect(guardTurnV1(root,guardStateV1(),["a/i.ts"],typescriptFactsV1,at(1000))).toEqual([]);
});
