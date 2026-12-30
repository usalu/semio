import Ajv from "ajv";
import manifestSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import manifests from "./sync-manifests.json" with {type:"json"};
import retention from "./sync-retention.json" with {type:"json"};
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {stageChangeActionV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,STAGE_SYNC_POLICY_V1,type StageSyncJournalV1} from "../🟦️.ts";
import fixture from "./🔣️change-decisions.json" with {type:"json"};

const oracle=join(import.meta.dir,"🐍️change-decision.py");
const python=(...args:string[])=>JSON.parse(spawnSync("python3",["-I",oracle,...args],{encoding:"utf8",maxBuffer:1<<26}).stdout);
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"stage-sync-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const fail=()=>new Error("cancelled");
const linked=(relative:string)=>relative.split("/").pop()==="node_modules";

test("the decision table equals the fixture and the python oracle for every combination (language-agnostic)",()=>{
 const rows=python("cases") as typeof fixture.cases;
 expect(rows).toEqual(fixture.cases);
 expect(rows.length).toBe(4*2*4*4*2*2*2);
 for(const row of fixture.cases){const {action,...input}=row;expect(stageChangeActionV1(input as never)).toBe(action as never);}
 for(const rule of STAGE_SYNC_POLICY_V1.rules)expect(STAGE_SYNC_POLICY_V1.actions).toContain(rule.action);
});

const same=(live:string,overlay:string,...skip:string[])=>{
 expect(python("compare",live,overlay,...skip)).toEqual([]);
 expect(spawnSync("diff",["-rq",...skip.flatMap(name=>["-x",name]),live,overlay],{encoding:"utf8"}).stdout).toBe("");
};

test("every kind of change in the live tree reaches the overlay through its rows: added, modified, removed, renamed, type-changed; compared with python and diff -rq",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 put(live,"✏️s/a/one.rs","1\n");put(live,"✏️s/a/two.rs","2\n");put(live,"✏️s/b/deep/x.txt","x\n");put(live,"✏️s/c/f","file\n");put(live,"✏️s/d/sub/g","g\n");put(live,"✏️s/node_modules/dep/i.js","i\n");put(live,"✏️s/e/target","t\n");
 await stageSyncTreeV1(join(live,"✏️s"),join(overlay,"✏️s"),"✏️s",linked,fail);
 same(join(live,"✏️s"),join(overlay,"✏️s"),"node_modules");
 expect(lstatSync(join(overlay,"✏️s/node_modules")).isSymbolicLink()).toBe(true);
 put(live,"✏️s/a/new.rs","n\n");
 writeFileSync(join(live,"✏️s/a/one.rs"),"changed\n");utimesSync(join(live,"✏️s/a/one.rs"),new Date(1e9),new Date(1e9));
 rmSync(join(live,"✏️s/a/two.rs"));
 renameSync(join(live,"✏️s/b"),join(live,"✏️s/b2"));
 rmSync(join(live,"✏️s/c/f"));mkdirSync(join(live,"✏️s/c/f"));put(live,"✏️s/c/f/inner","i\n");
 rmSync(join(live,"✏️s/d"),{recursive:true});put(live,"✏️s/d","now a file\n");
 symlinkSync("a/new.rs",join(live,"✏️s/link"));
 put(live,"✏️s/node_modules/dep/ignored.js","never reported\n");
 const rows=[["m",1,"✏️s/a"],["a",0,"✏️s/a/new.rs"],["m",0,"✏️s/a/one.rs"],["r",0,"✏️s/a/two.rs"],["n",1,"✏️s/b"],["n",1,"✏️s/b2"],["r",0,"✏️s/c/f"],["a",1,"✏️s/c/f"],["r",1,"✏️s/d"],["a",0,"✏️s/d"],["a",0,"✏️s/link"],["m",0,"✏️s/node_modules/dep/ignored.js"]] as const;
 const applied=await stageSyncRowsV1(live,overlay,"✏️s",rows,linked,fail);
 expect(applied).toBeLessThan(rows.length);
 same(join(live,"✏️s"),join(overlay,"✏️s"),"node_modules");
 expect(readlinkSync(join(overlay,"✏️s/link"))).toBe("a/new.rs");
 expect(existsSync(join(overlay,"✏️s/b"))).toBe(false);
 expect(readFileSync(join(overlay,"✏️s/c/f/inner"),"utf8")).toBe("i\n");
 expect(lstatSync(join(overlay,"✏️s/d")).isFile()).toBe(true);
 expect(existsSync(join(overlay,"✏️s/node_modules/dep/ignored.js"))).toBe(true);
 const stop=new AbortController();stop.abort();
 await expect(stageSyncRowsV1(live,overlay,"✏️s",rows,linked,fail,stop.signal)).rejects.toThrow();
}));

test("a row whose parent the overlay lacks, and a case-only rename, are repaired from the live state",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 put(live,"✏️s/p/keep","k\n");await stageSyncTreeV1(join(live,"✏️s"),join(overlay,"✏️s"),"✏️s",linked,fail);
 put(live,"✏️s/q/r/deep.txt","d\n");
 await stageSyncRowsV1(live,overlay,"✏️s",[["a",0,"✏️s/q/r/deep.txt"]],linked,fail);
 same(join(live,"✏️s"),join(overlay,"✏️s"));
 renameSync(join(live,"✏️s/p/keep"),join(live,"✏️s/p/KEEP"));
 await stageSyncRowsV1(live,overlay,"✏️s",[["n",0,"✏️s/p/keep"],["n",0,"✏️s/p/KEEP"]],linked,fail);
 same(join(live,"✏️s"),join(overlay,"✏️s"));
}));

const journal=(over:Partial<Record<keyof StageSyncJournalV1,unknown>>={}):StageSyncJournalV1=>({
 excluder:()=>()=>false,
 cursor:async()=>({epoch:"0123456789abcdef",seq:5}),
 since:async()=>({exact:true as const,cursor:{epoch:"0123456789abcdef",seq:9},rows:[["m",0,"✏️s/x"] as const]}),
 ...over,
}) as StageSyncJournalV1;
const plan=(directory:string,journalPort:StageSyncJournalV1|null,extra:Partial<Parameters<typeof stagePlanSyncV1>[0]>={})=>stagePlanSyncV1({manifest:join(directory,"m.json"),journal:journalPort,warm:true,resync:false,names:["node_modules"],walked:[],now:()=>1000,render:reason=>reason,...extra});

test("only complete cursor manifests can authorize journal replay",scratch(async directory=>{
 const validate=new Ajv().compile(manifestSchema.definitions.Manifest);
 const stamp={version:1,epoch:"0123456789abcdef",seq:5,at:900,roots:["✏️s"],staged:[]};
 for(const row of manifests){
  const value={...stamp,...row.patch};
  expect(validate(value)).toBe(row.valid);
  writeFileSync(join(directory,"m.json"),JSON.stringify(value));
  const result=await plan(directory,journal());
  if(row.valid)expect(result.mode).toBe("journal");
  else expect(result).toMatchObject({mode:"full",reason:typeof value.version==="number"&&value.version!==1?"record-version":"record-unreadable"});
 }
}));

test("the plan: journal rows when the journal vouches (the paths the stage wrote last time are judged again), a full walk with the cursor taken first otherwise, always with the reason",scratch(async directory=>{
 const stamp={version:1 as const,epoch:"0123456789abcdef",seq:5,at:900,roots:["✏️s"],staged:["✏️s/staged.rs"]};
 writeStageSyncManifestV1(join(directory,"m.json"),stamp);
 const ok=await plan(directory,journal());
 expect(ok.mode).toBe("journal");
 if(ok.mode==="journal"){expect(ok.rows.map(row=>row[2])).toEqual(["✏️s/staged.rs","✏️s/x"]);expect(ok.cursor.seq).toBe(9);}
 const refused=await plan(directory,journal({since:async()=>({exact:false,reason:"gap"})}));
 expect(refused).toMatchObject({mode:"full",reason:"gap",cursor:{seq:5}});
 expect(await plan(directory,journal(),{resync:true})).toMatchObject({mode:"full",reason:"forced"});
 expect(await plan(directory,journal(),{warm:false})).toMatchObject({mode:"full",reason:"cold"});
 expect(await plan(directory,journal(),{now:()=>900+STAGE_SYNC_POLICY_V1.resyncAfterSeconds*1000+1})).toMatchObject({mode:"full",reason:"aged"});
 expect(await plan(directory,journal({since:async()=>({exact:true,cursor:{epoch:"0123456789abcdef",seq:9},rows:[["r",1,""]]})}))).toMatchObject({mode:"full",reason:"root"});
 expect(await plan(directory,journal({since:async()=>{throw new Error("x");}}))).toMatchObject({mode:"full",reason:"unreachable"});
 const none=await plan(directory,null);
 expect(none).toMatchObject({mode:"full",reason:"disabled"});expect((none as {cursor?:unknown}).cursor).toBeUndefined();
 writeFileSync(join(directory,"m.json"),"{torn");
 expect(await plan(directory,journal())).toMatchObject({mode:"full",reason:"record-unreadable"});
 writeStageSyncManifestV1(join(directory,"m.json"),undefined);
 expect(existsSync(join(directory,"m.json"))).toBe(false);
 expect(await plan(directory,journal())).toMatchObject({mode:"full",reason:"record-missing"});
}));

test("a path below a walked root is not linked even when the journal excludes it; other excluded paths stay linked",scratch(async directory=>{
 const walked=await plan(directory,journal({excluder:()=>(path:string)=>path.includes("🎫️tickets")}),{walked:["a/🎫️tickets"],warm:false});
 expect(walked.linked("a/🎫️tickets")).toBe(false);expect(walked.linked("a/🎫️tickets/x/node_modules")).toBe(true);expect(walked.linked("b/🎫️tickets")).toBe(true);
}));

test("an interrupted run keeps the cursor and the age of a journal sync and adds the staged paths; a full walk keeps nothing (fixture and python oracle)",()=>{
 const rows=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️sync-retention.py"),join(import.meta.dir,"sync-retention.json")],{encoding:"utf8",maxBuffer:1<<26}).stdout);
 expect(rows).toEqual(retention.cases);
 expect(retention.cases.length).toBeGreaterThan(3);
 for(const row of retention.cases)expect(stageKeepSyncManifestV1((row.held??undefined) as never,{mode:row.mode as "journal"|"full"},row.staged)??null,row.name).toEqual(row.keep as never);
});

test("a live entry that vanishes after the listing and before the copy, the clone or the link is dropped from the overlay and the sync goes on, and one that appears later is picked up by the next sync",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-sync-race-")),live=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  const put=(path:string,text:string)=>{mkdirSync(dirname(join(live,path)),{recursive:true});writeFileSync(join(live,path),text);};
  put("a/gone","x");put("a/stays","y");put("a/sub/gone2","z");symlinkSync("missing",join(live,"a/link"));
  mkdirSync(join(overlay,"a"),{recursive:true});writeFileSync(join(overlay,"a/gone"),"old");
  const listed:string[]=[];
  const hooks={listed:(folder:string)=>{listed.push(folder);rmSync(join(folder,"gone"),{force:true});rmSync(join(folder,"gone2"),{force:true});rmSync(join(folder,"link"),{force:true});}};
  await stageSyncTreeV1(join(live,"a"),join(overlay,"a"),"a",()=>false,()=>new Error("cancelled"),undefined,true,hooks);
  expect(listed.length).toBe(2);
  expect(existsSync(join(overlay,"a/stays"))).toBe(true);
  expect(lstatSync(join(overlay,"a/gone"),{throwIfNoEntry:false})).toBeUndefined();
  expect(lstatSync(join(overlay,"a/sub/gone2"),{throwIfNoEntry:false})).toBeUndefined();
  expect(lstatSync(join(overlay,"a/link"),{throwIfNoEntry:false})).toBeUndefined();
  put("a/late","l");
  await stageSyncTreeV1(join(live,"a"),join(overlay,"a"),"a",()=>false,()=>new Error("cancelled"));
  expect(readFileSync(join(overlay,"a/late"),"utf8")).toBe("l");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
