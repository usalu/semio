import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {stageTestV1,withStageOverlayV1} from "../../🟦️.ts";
import {STAGE_POOL_POLICY_V1,stagePoolCountV1,stagePoolPickV1} from "../🟦️.ts";
import {snapshotPruneStagesV1} from "../../../../📸️snapshot/🪨️lane-store/🟦️.ts";
import {toolOverlayV1} from "../../🧹️retention/🟦️.ts";
import {OMITTED_FOLDERS_V1,omittedFailuresV1,omittedOutputFoldersV1} from "../../../../🫥️omitted/🟦️.ts";
import {LIVE,deaf,liveTree,ports,put,request,stageFolder,still} from "./🎬️scene.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"stage-pool-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const read=(root:string,path:string):string|undefined=>existsSync(join(root,path))?readFileSync(join(root,path),"utf8"):undefined;
const asLive=(live:string,overlay:string,paths:readonly string[])=>{for(const path of paths)expect([path,read(overlay,path)]).toEqual([path,read(live,path)]);};
const child=(mode:string,directory:string,live:string,stage:string)=>spawn(process.execPath,[join(import.meta.dir,"👶️child.ts"),mode,directory,live,stage],{stdio:["ignore","ignore","inherit"]});
const ended=(process:ReturnType<typeof child>)=>new Promise<Readonly<{code:number|null;signal:string|null}>>(done=>process.on("close",(code,signal)=>done({code,signal})));
const aside=(directory:string)=>readdirSync(join(directory,"base")).filter(name=>/^trash-pool-0-[0-9a-f]{6}$/u.test(name));
const until=async(ready:()=>boolean,ended:Promise<unknown>,limit:number=60000)=>{
 let over=false;const stop=()=>{over=true;},deadline=Date.now()+limit;ended.then(stop,stop);
 while(!ready()){
  if(over||Date.now()>deadline)throw Error(over?"the run ended before it was ready":"not ready within "+limit+" ms");
  await new Promise(done=>setTimeout(done,5));
 }
};

const many=(live:string,count:number)=>{for(let index=0;index<count;index++)put(live,`✏️s/many/${index%50}/${index}.txt`,"x\n");};

for(const [name,journal] of [["walking",null],["journal",still]] as const)test("two stages in one overlay leave nothing of the first for the second ("+name+")",scratch(async directory=>{
 const live=liveTree(directory),first=stageFolder(directory,"first",live,{"✏️s/added/new.txt":"new\n","✏️s/changed.txt":"staged\n"},["✏️s/gone.txt"]),second=stageFolder(directory,"second",live),run=ports(directory,1,{journal:journal as never});
 let used="";
 await withStageOverlayV1(request(live,first),run,async overlay=>{
  used=overlay;expect(overlay.endsWith("pool-0")).toBe(true);
  expect([read(overlay,"✏️s/added/new.txt"),read(overlay,"✏️s/changed.txt"),read(overlay,"✏️s/gone.txt")]).toEqual(["new\n","staged\n",undefined]);
  put(overlay,"✏️s/written.txt","by a test\n");put(overlay,"✏️s/dir/target/out.o","o\n");put(overlay,".🧬semio/🦑️repo/🎫️tickets/T/🗑️generated/log","log\n");
  const path=join(overlay,"✏️s/keep.txt"),before=statSync(path);writeFileSync(path,"KEEP\n");utimesSync(path,before.atime,before.mtime);
  rmSync(join(overlay,"✏️s/dir/inner.txt"));
 });
 const lines:string[]=[];
 await withStageOverlayV1(request(live,second,line=>lines.push(line)),run,async overlay=>{
  expect(overlay).toBe(used);
  asLive(live,overlay,["✏️s/added/new.txt","✏️s/changed.txt","✏️s/gone.txt","✏️s/written.txt","✏️s/keep.txt","✏️s/dir/inner.txt"]);
  expect(existsSync(join(overlay,"✏️s/added"))).toBe(false);expect(existsSync(join(overlay,"✏️s/dir/target"))).toBe(false);
  expect(readdirSync(join(overlay,".🧬semio/🦑️repo/🎫️tickets"))).toEqual([]);
 });
 expect(lines.some(line=>line.includes("refreshed"))).toBe(true);
 expect(lines.some(line=>line.includes("recorded"))).toBe(true);
 expect(aside(directory)).toEqual([]);
}));

test("a run killed while the real folders are copied leaves half folders that the next run never moves back",scratch(async directory=>{
 const live=liveTree(directory);many(live,4000);
 const stage=stageFolder(directory,"stage",live),overlay=join(directory,"base/pool-0"),first=child("run",directory,live,stage),end=ended(first);
 await until(()=>existsSync(join(overlay,"✏️s/many")),end);first.kill("SIGKILL");await end;
 expect(existsSync(join(overlay,".land-overlay"))).toBe(false);
 put(overlay+".real","✏️s/half.txt","half\n");
 await withStageOverlayV1(request(live,stage),ports(directory),async used=>{
  expect(existsSync(join(used,"✏️s/half.txt"))).toBe(false);
  expect(readdirSync(join(used,"✏️s/many")).flatMap(name=>readdirSync(join(used,"✏️s/many",name))).length).toBe(4000);
 });
 expect(aside(directory).length).toBe(1);
}),300000);

test("SIGTERM during a copy of several thousand small files ends the run within 2 seconds",scratch(async directory=>{
 const live=liveTree(directory);many(live,8000);
 const stage=stageFolder(directory,"stage",live),overlay=join(directory,"base/pool-0"),run=child("cli",directory,live,stage),end=ended(run);
 await until(()=>existsSync(join(overlay,"✏️s/many")),end);
 const sent=Date.now();run.kill("SIGTERM");
 expect((await end).code).toBe(130);
 expect(Date.now()-sent).toBeLessThan(2000);
}),300000);

test("the count of a machine and the pick of an overlay equal the fixture and the python oracle (language-agnostic)",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout);
 expect(STAGE_POOL_POLICY_V1.rules).toEqual(fixture.rules);expect(STAGE_POOL_POLICY_V1.otherwise).toBe(fixture.otherwise);
 expect(fixture.counts.map(row=>stagePoolCountV1({memoryBytes:row.memoryGibibytes*1073741824,cores:row.cores}))).toEqual(oracle.counts);
 expect(oracle.counts).toEqual(fixture.counts.map(row=>row.count));
 expect(fixture.picks.map(row=>stagePoolPickV1(row.slots,row.stage)??null)).toEqual(oracle.picks);
 expect(oracle.picks).toEqual(fixture.picks.map(row=>row.pick));
});

test("left-out folders are empty real folders; a named file below one brings its own folder only and its output folder exists",scratch(async directory=>{
 const live=liveTree(directory),named=".🧬semio/🦑️repo/🎫️tickets/T/input.ts";
 put(live,named,'export const out=".🧬semio/🦑️repo/🎫️tickets/T/🗑️generated/run-";\n');
 const stage=stageFolder(directory,"stage",live);
 await withStageOverlayV1(request(live,stage),ports(directory),async overlay=>{
  for(const folder of [".🧬semio/🌐hub",".🧬semio/🦑️repo/🎫️tickets"]){expect(lstatSync(join(overlay,folder)).isDirectory()).toBe(true);expect(readdirSync(join(overlay,folder))).toEqual([]);}
  expect(read(overlay,".🧬semio/🦑️repo/note.md")).toBe("note\n");
 });
 await withStageOverlayV1({...request(live,stage),files:[named],cwd:live},ports(directory),async overlay=>{
  expect(read(overlay,named)).toBe(read(live,named));
  expect(existsSync(join(overlay,".🧬semio/🦑️repo/🎫️tickets/U"))).toBe(false);
  expect(lstatSync(join(overlay,".🧬semio/🦑️repo/🎫️tickets/T/🗑️generated")).isDirectory()).toBe(true);
 });
 await expect(withStageOverlayV1(request(live,stage),ports(directory,1,{omitted:{...OMITTED_FOLDERS_V1,needed:[".🧬semio/🌐hub/absent.bin"]}}),async()=>{})).rejects.toMatchObject({key:"stage-run.omitted.needed"});
}));

test("output that misses a path below a left-out folder names it, and literal output folders are read from a source",()=>{
 expect(omittedFailuresV1(["error: ENOENT: no such file or directory, open '/o/.🧬semio/🌐hub/a.db'","ENOENT '/o/✏️s/x'"])).toEqual([".🧬semio/🌐hub/a.db"]);
 expect(omittedOutputFoldersV1('join(cwd,".🧬semio/🦑️repo/🎫️tickets/26/X/🗑️generated/a-"); "✏️s/🗑️generated"')).toEqual([".🧬semio/🦑️repo/🎫️tickets/26/X/🗑️generated"]);
});

test("a run killed in its body costs no rebuild: the next run lists what it wrote since the build ended and takes it back",scratch(async directory=>{
 const live=liveTree(directory),stage=stageFolder(directory,"stage",live);
 expect((await ended(child("kill-body",directory,live,stage))).signal).toBe("SIGKILL");
 const lines:string[]=[];
 await withStageOverlayV1(request(live,stage,line=>lines.push(line)),ports(directory,1,{journal:still as never}),async overlay=>{asLive(live,overlay,["✏️s/keep.txt","✏️s/killed.txt"]);});
 expect(lines.some(line=>line.includes("record is open"))).toBe(true);expect(lines.some(line=>line.includes("set aside"))).toBe(false);expect(lines.some(line=>line.includes("full walk"))).toBe(false);
 expect(aside(directory)).toEqual([]);
}));

test("a clock of the process that is ahead of or behind the file system hides no write",scratch(async directory=>{
 const live=liveTree(directory),stage=stageFolder(directory,"stage",live);
 for(const skew of [86_400_000,-86_400_000]){
  const run=ports(directory,1,{now:()=>Date.now()+skew});
  await withStageOverlayV1(request(live,stage),run,async overlay=>{put(overlay,"✏️s/skewed.txt","s\n");});
  await withStageOverlayV1(request(live,stage),run,async overlay=>{asLive(live,overlay,["✏️s/skewed.txt"]);});
 }
}));

test("when every overlay is held a run reports the holder and waits, cancellably; release() of the holder lets it run while the holder still waits",scratch(async directory=>{
 const live=liveTree(directory),stage=stageFolder(directory,"stage",live),other=stageFolder(directory,"other",live),lines:string[]=[],order:string[]=[];
 let free!:()=>Promise<void>,finish!:()=>void;
 const holding=withStageOverlayV1(request(live,stage),ports(directory),async(_overlay,_changeset,_policy,release)=>{free=release;await new Promise<void>(done=>{finish=done;});order.push("first ended");});
 await until(()=>free!==undefined,holding);
 const stop=new AbortController(),cancelled=withStageOverlayV1(request(live,other,()=>{},stop.signal),ports(directory),async()=>{});
 setTimeout(()=>stop.abort(),100);
 await expect(cancelled).rejects.toMatchObject({code:"cancelled"});
 const waiting=withStageOverlayV1(request(live,other,line=>lines.push(line)),ports(directory),async()=>{order.push("second ran");});
 await until(()=>lines.some(line=>line.includes("held by")),waiting);
 expect(order).toEqual([]);
 expect(lines.some(line=>line.includes(stage.split("/").at(-1)!)&&line.includes("since"))).toBe(true);
 await free();await free();await waiting;
 expect(order).toEqual(["second ran"]);
 finish();await holding;
 expect(order).toEqual(["second ran","first ended"]);
}));

test("a journal that does not answer leads to a walk with its reason",scratch(async directory=>{
 const live=liveTree(directory),stage=stageFolder(directory,"stage",live),run=ports(directory,1,{journal:deaf as never}),lines:string[]=[];
 await withStageOverlayV1(request(live,stage),run,async()=>{});
 put(live,"✏️s/late.txt","late\n");
 await withStageOverlayV1(request(live,stage,line=>lines.push(line)),run,async overlay=>{asLive(live,overlay,["✏️s/late.txt"]);});
 expect(lines.some(line=>line.includes("full walk")&&line.includes("did not answer"))).toBe(true);
}));

test("neither the idle stage retirement nor the disk recovery names a pool overlay",scratch(async directory=>{
 for(const name of ["pool-0","trash-pool-0-abcdef","st-agent-abcdef"]){mkdirSync(join(directory,name));put(directory,name+".lock","");for(const path of [name,name+".lock"])utimesSync(join(directory,path),new Date(0),new Date(0));}
 expect(await snapshotPruneStagesV1(directory,Date.now(),{idleMs:0,recent:0,mountPoints:()=>[]})).toEqual(["st-agent-abcdef"]);
 put(directory,"pool-1/.land-overlay","x");put(directory,"pool-1.lock","");put(directory,"pool-1.sync.json","{}");
 for(const name of ["pool-1","pool-1.lock","pool-1.sync.json","pool-0","trash-pool-0-abcdef"])expect([name,toolOverlayV1(directory,name)]).toEqual([name,false]);
}));

test("a selected test that lies in or names a ticket gets it like a named one",scratch(async directory=>{
 const live=liveTree(directory),selected=".🧬semio/🦑️repo/🎫️tickets/T/input.ts",record=".🧬semio/🦑️repo/🎫️tickets/26/12/27/SLUG/data.json";
 put(live,record,"{}\n");put(live,selected,'export const data="'+record+'";\n');
 let seen:unknown;
 await stageTestV1(request(live,stageFolder(directory,"stage",live)),ports(directory,1,{affected:async()=>[selected],tests:async input=>{seen=[read(input.overlay,selected)===read(live,selected),read(input.overlay,record)];return {passed:true,lines:[]};}}));
 expect(seen).toEqual([true,"{}\n"]);
}));
