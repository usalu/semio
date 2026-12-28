/** 🧪️ Change groups: nothing of a group leaves early, a kill at any step ends in all or nothing, parallel writers lose no row, and the replica twin carries a released group as one set.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendConflictEventV1,conflictedV1,openConflictsV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {closeReplicaV1,openReplicaV1,publishOnceV1,followOnceV1,refreshV1} from "../../🔁️replica/🟦️.ts";
import {readEventsV1} from "../../📒️journal/🟦️.ts";
import {freeOrphanHoldsV1,groupEventsV1,openGroupsV1,openGroupV1,publishGroupV1,recoverGroupsV1,releaseGroupV1,GroupRefusalV1,type GroupMemberV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`group-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const read=(root:string,path:string):string|null=>existsSync(join(root,path))?readFileSync(join(root,path),"utf8"):null;
const bytes=(text:string):Uint8Array=>new TextEncoder().encode(text);
const before={"a/importer.ts":"old\n","a/gone.ts":"gone\n"} as const;
const change:readonly GroupMemberV1[]=[{path:"a/importer.ts",after:bytes("import './module'\n")},{path:"a/module.ts",after:bytes("new\n")},{path:"a/gone.ts",after:null}];
const seeded=():string=>{const root=temp("tree");for(const [path,text] of Object.entries(before))write(root,path,text);return root;};
const state=(root:string)=>change.map(member=>read(root,member.path));
const none=["old\n",null,"gone\n"],all=["import './module'\n","new\n",null];
const held=(root:string)=>change.filter(member=>conflictedV1(root,member.path)).map(member=>member.path);

test("a published group writes everything, frees every path, hints once and leaves a schema-valid log",()=>{
 const root=seeded(),result=publishGroupV1(root,change,{author:"test"});
 expect([result.outcome,state(root),held(root),openGroupsV1(groupEventsV1(root))]).toEqual(["published",all,[],[]]);
 const hints=readdirSync(join(root,".cache","f","hints"));
 expect(hints).toEqual([`${result.group}.hint`]);
 expect(readFileSync(join(root,".cache","f","hints",hints[0]!),"utf8").split("\n")).toEqual(change.map(member=>member.path));
 const valid=new Ajv({strict:false}).compile({...schema.definitions.GroupEvent,definitions:schema.definitions});
 expect(groupEventsV1(root).map(event=>valid(event))).toEqual(groupEventsV1(root).map(()=>true));
});

test("every path is held while any file is written and until the group is checked",()=>{
 const root=seeded(),seen:string[][]=[];
 publishGroupV1(root,change,{author:"test",step:name=>{if(name.startsWith("written:")||name==="checked")seen.push(held(root));}});
 expect(seen).toEqual(seen.map(()=>change.map(member=>member.path)));
 expect(seen.length).toBe(3);
});

test("a failed check touches nothing and is remembered; anyway publishes with the reason",()=>{
 const root=seeded(),check=()=>[{path:"a/importer.ts",reason:"missing-file"}];
 const waiting=publishGroupV1(root,change,{author:"test",check});
 expect([waiting.outcome,state(root),held(root),groupEventsV1(root).at(-1)!.event]).toEqual(["waiting",none,[],"group-waiting"]);
 expect(publishGroupV1(root,change,{author:"test",check,anyway:"known"}).outcome).toBe("published");
});

test("a member that changes underneath stops the group and only its own files are put back",()=>{
 const root=seeded();
 const result=publishGroupV1(root,change,{author:"test",step:name=>{if(name==="written:a/module.ts")write(root,"a/importer.ts","theirs\n");}});
 expect([result.outcome,result.problems.map(problem=>problem.path),state(root),held(root)]).toEqual(["stopped",["a/importer.ts"],["theirs\n",null,"gone\n"],[]]);
});

describe("a kill at any step ends in all or nothing",()=>{
 const steps:string[]=[];
 publishGroupV1(seeded(),change,{author:"test",step:name=>steps.push(name)});
 const module=join(import.meta.dir,"..","🟦️.ts");
 for(const at of steps)test(at,()=>{
  const root=seeded();
  const script=`const {publishGroupV1}=await import(${JSON.stringify(module)});publishGroupV1(${JSON.stringify(root)},${JSON.stringify(change.map(member=>({path:member.path,after:member.after&&[...member.after]})))}.map(m=>({path:m.path,after:m.after&&new Uint8Array(m.after)})),{author:"test",step:name=>{if(name===${JSON.stringify(at)})process.kill(process.pid,"SIGKILL");}});`;
  const child=spawnSync(process.execPath,["-e",script]);
  expect(child.signal).toBe("SIGKILL");
  recoverGroupsV1(root);
  const reached=state(root);
  expect([none,all]).toContainEqual(reached);
  expect([held(root),openGroupsV1(groupEventsV1(root))]).toEqual([[],[]]);
 },30_000);
});

test("a path with a real conflict or held by another group is refused before anything is touched",()=>{
 const root=seeded();
 appendConflictEventV1(root,{event:"conflict-detected",path:"a/importer.ts",hlc:"1-000000-x",sha256:"0".repeat(64),base:null,local:null,reason:"diverged",held:true,atMs:1});
 expect(()=>publishGroupV1(root,change,{author:"test"})).toThrow(GroupRefusalV1);
 expect([state(root),openConflictsV1(root).get("a/importer.ts")!.hlc]).toEqual([none,"1-000000-x"]);
 expect(()=>publishGroupV1(seeded(),[{path:".cache/x",after:bytes("x")}],{author:"test"})).toThrow(GroupRefusalV1);
 expect(()=>publishGroupV1(seeded(),Array.from({length:257},(_,index)=>({path:`f/${index}`,after:bytes("x")})),{author:"test"})).toThrow(GroupRefusalV1);
});

test("four processes appending to the conflict log at once lose no row",async()=>{
 const root=temp("log"),module=join(import.meta.dir,"..","..","🔁️replica","📣️conflicts","🔒️holds","🟦️.ts");
 const children=[0,1,2,3].map(writer=>Bun.spawn([process.execPath,"-e",`const {appendConflictEventV1}=await import(${JSON.stringify(module)});for(let i=0;i<400;i++)appendConflictEventV1(${JSON.stringify(root)},{event:"conflict-detected",path:"w${writer}/"+i,hlc:"g",sha256:"0".repeat(64),base:null,local:null,reason:"change-group",held:true,atMs:i});`]));
 await Promise.all(children.map(child=>child.exited));
 expect(openConflictsV1(root).size).toBe(1600);
},60_000);

test("the replica twin sends nothing while a group is held and one set after its release",async()=>{
 const store=temp("store"),sender=temp("sender"),receiver=temp("receiver");
 const options=(worktree:string,originId:string)=>({worktree,storeRoot:store,originId,groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 const a=await openReplicaV1(options(sender,"a"),()=>{}),b=await openReplicaV1(options(receiver,"b"),()=>{});
 try{
  await refreshV1(a);await refreshV1(b);
  for(const [path,text] of Object.entries(before))write(sender,path,text);
  write(receiver,"b.txt","b\n");
  await publishOnceV1(b,undefined,["b.txt"]);
  await publishOnceV1(a,undefined,Object.keys(before));
  const sent=async()=>(await readEventsV1(store,"a",undefined)).events;
  const start=(await sent()).length,paths=change.map(member=>member.path);
  const group=openGroupV1(sender,change,{author:"test"});
  write(sender,"a/importer.ts","import './module'\n");write(sender,"a/module.ts","new\n");
  const early=(await publishOnceV1(a,undefined,paths)).published;
  releaseGroupV1(sender,group,"group-released");
  await publishOnceV1(a,undefined,paths);
  const events=(await sent()).slice(start);
  expect(early).toBe(0);
  expect(events.map(event=>[event.path,event.operation,event.set?.size]).sort()).toEqual([["a/gone.ts","delete",3],["a/importer.ts","put",3],["a/module.ts","put",3]]);
  await followOnceV1(b);
  expect(change.map(member=>read(receiver,member.path))).toEqual(all);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("a reassert of another process that runs while a release has freed and hinted its rows but not yet recorded itself holds nothing again",async()=>{
 const root=seeded(),open=openGroupV1(root,change,{author:"test"}),module=join(import.meta.dir,"..","🟦️.ts");
 let other:Promise<number>|undefined;
 releaseGroupV1(root,open,"group-released","",{step:name=>{
  if(name!=="hinted")return;
  const child=spawn(process.execPath,["-e",`import(${JSON.stringify(module)}).then(groups=>groups.reassertGroupsV1(${JSON.stringify(root)}))`],{stdio:"ignore"});
  other=new Promise(done=>child.on("exit",code=>done(code??-1)));
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,1500);
 }});
 expect(await other!).toBe(0);
 expect([held(root),openGroupsV1(groupEventsV1(root))]).toEqual([[],[]]);
},30_000);

test("holds of a group the log records as released are freed and hinted, holds of an open group and of other reasons stay",()=>{
 const root=seeded(),closed=openGroupV1(root,change,{author:"test"});
 releaseGroupV1(root,closed,"group-released");
 for(const member of change.slice(0,2))appendConflictEventV1(root,{event:"conflict-detected",path:member.path,hlc:closed.group,sha256:"0".repeat(64),base:null,local:null,reason:"change-group",held:true,atMs:1});
 appendConflictEventV1(root,{event:"conflict-detected",path:"b/other.ts",hlc:"1797000000000-000000-peer",sha256:"0".repeat(64),base:null,local:null,reason:"diverged",held:true,atMs:1});
 openGroupV1(root,[{path:"c/open.ts",after:bytes("open\n")}],{author:"test",group:"still-open"});
 expect([...freeOrphanHoldsV1(root)].sort()).toEqual(["a/importer.ts","a/module.ts"]);
 expect([held(root),conflictedV1(root,"b/other.ts"),conflictedV1(root,"c/open.ts"),freeOrphanHoldsV1(root)]).toEqual([[],true,true,[]]);
 expect(readdirSync(join(root,".cache","f","hints")).some(name=>name.startsWith("orphans-"))).toBe(true);
});
