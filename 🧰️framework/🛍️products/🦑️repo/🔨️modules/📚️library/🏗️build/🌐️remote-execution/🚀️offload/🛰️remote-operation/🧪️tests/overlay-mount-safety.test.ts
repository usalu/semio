import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {closeSync,existsSync,ftruncateSync,lutimesSync,mkdirSync,mkdtempSync,openSync,readdirSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync,type Stats} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import vector from "./overlay-mount-safety.json" with {type:"json"};
import * as clean from "../🧼️clean/🟦️.ts";

/** 🧪️ Contract: no overlay collection removes a short-root cache partition, a mount point or a folder holding one, a folder in use or one with a fresh write inside, and it counts allocated bytes of one device. */
type Row=Readonly<{name:string;files:readonly Readonly<{path:string;bytes:number;ageHours:number;sparse?:boolean}>[];link?:string;held?:boolean;mounts?:readonly string[];verdict:string}>;
const HOUR=3_600_000,rows=vector.entries as readonly Row[],roots:string[]=[],children:ReturnType<typeof Bun.spawn>[]=[];
const policy=fileURLToPath(new URL("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json",import.meta.url));
const fresh=(directory=tmpdir())=>{const root=realpathSync(mkdtempSync(join(directory,"overlay-mount-")));roots.push(root);return root;};
afterAll(async()=>{for(const child of children){child.kill();await child.exited;}for(const root of roots)rmSync(root,{recursive:true,force:true});});

/** 🪪️ The rows as a tool would leave them in an overlay base (a stage overlay name and the finished-clone marker), and one aged folder a person named by hand. */
const made=(list:readonly Row[]):Row[]=>[...list.map(row=>row.verdict==="protected"?row:{...row,name:`st-${row.name}-0a1b2c`,files:[...row.files,{path:".land-overlay",bytes:1,ageHours:vector.folderAgeHours}]}),{name:"third-build-staging",files:[{path:"notes",bytes:10,ageHours:vector.folderAgeHours}],verdict:"foreign"}];
const age=(path:string,hours:number)=>{const at=new Date(Date.now()-hours*HOUR);utimesSync(path,at,at);};
function build(base:string,row:Row):string{
 const directory=join(base,row.name),folders=new Set([directory]);
 mkdirSync(directory,{recursive:true});
 for(const file of row.files){
  const path=join(directory,...file.path.split("/"));
  for(let at=dirname(path);at!==directory;at=dirname(at))folders.add(at);
  mkdirSync(dirname(path),{recursive:true});
  if(file.sparse){const handle=openSync(path,"w");ftruncateSync(handle,file.bytes);closeSync(handle);}else writeFileSync(path,"x".repeat(file.bytes));
  age(path,file.ageHours);
 }
 if(row.link!==undefined){const target=join(dirname(base),row.link);mkdirSync(target,{recursive:true});writeFileSync(join(target,"young"),"x");const link=join(directory,"link");symlinkSync(target,link,"junction");const at=new Date(Date.now()-vector.folderAgeHours*HOUR);lutimesSync(link,at,at);}
 for(const folder of[...folders].sort((first,second)=>second.length-first.length))age(folder,vector.folderAgeHours);
 if(row.held&&process.platform!=="win32")children.push(Bun.spawn([process.execPath,"-e","setTimeout(()=>{},120000)"],{cwd:directory,stdout:"ignore",stderr:"ignore"}));
 return directory;
}
const oracle=(names:readonly string[],surveyed:readonly Readonly<{path:string;mounts:readonly string[]}>[])=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./overlay-mount-safety.py",import.meta.url))],{input:JSON.stringify({policy,names,roots:surveyed}),encoding:"utf8"});
 expect(run.stderr).toBe("");
 return JSON.parse(run.stdout) as {protected:boolean[];surveys:{newestMs:number;bytes:number}[]};
};
const device=(directory:string,row:Row)=>{const mounted=new Set((row.mounts??[]).map(mount=>resolve(directory,mount)));return(path:string,info:Stats)=>mounted.has(path)?info.dev+1:info.dev;};
const verdicts=(list:readonly Row[],names:readonly string[])=>list.filter(row=>row.mounts===undefined&&names.includes(row.verdict)).map(row=>row.name).sort();

test("the short-root partitions of the budget policy are protected names, whatever their case",()=>{
 const expected=oracle(vector.names.map(row=>row.name),[]).protected;
 expect(expected).toEqual(vector.names.map(row=>row.protected));
 expect(vector.names.map(row=>clean.remoteCleanProtectedNameV1(row.name))).toEqual(expected);
});

test("a survey finds the newest write inside, the allocated bytes of one device and every mount point",async()=>{
 const base=join(fresh(),"base"),built=rows.map(row=>build(base,row)),expected=oracle([],rows.map((row,index)=>({path:built[index]!,mounts:row.mounts??[]}))).surveys;
 for(const[index,row]of rows.entries()){
  const found=await clean.remoteCleanSurveyV1(built[index]!,{device:device(built[index]!,row)});
  expect(found.blocked,row.name).toBe(row.verdict==="mounted"?"mounted":undefined);
  if(row.mounts?.includes("."))continue;
  expect(found.bytes,row.name).toBe(expected[index]!.bytes);
  expect(Math.abs(found.newestMs-expected[index]!.newestMs),row.name).toBeLessThan(2);
  if(row.files.some(file=>file.sparse))expect(found.bytes).toBeLessThan(row.files[0]!.bytes);
  if(row.verdict==="young")expect(Date.now()-found.newestMs).toBeLessThan(6*HOUR);
 }
});

test("the store-safe cleanup keeps mount points and folders in use and removes the rest",async()=>{
 const base=join(fresh(),"base"),chosen=rows.filter(row=>row.verdict!=="young"),built=new Map(chosen.map(row=>[row.name,build(base,row)]));
 const files={...clean.REMOTE_CLEAN_FILES_V1,refusal:(path:string)=>{const row=chosen.find(item=>built.get(item.name)===path)!;return clean.remoteCleanRefusalV1(path,{device:device(path,row)});}};
 const done=await clean.cleanRemoteRootsV1({base,checkout:join(base,"..","checkout"),stores:[],names:chosen.map(row=>row.name),files});
 const gone=chosen.filter(row=>row.verdict==="aged"||(row.held&&process.platform==="win32")).map(row=>row.name).sort();
 expect([...done.removed].sort()).toEqual(gone);
 for(const row of chosen)expect(existsSync(built.get(row.name)!),row.name).toBe(!gone.includes(row.name));
 for(const row of done.kept)expect(row.reason as string).toBe(chosen.find(item=>item.name===row.name)!.verdict);
},120_000);

test("`fleet collect` overlays removes only aged folders and reports their allocated bytes",async()=>{
 const{realFleetCollectorsV1}=await import("../../../../🧺️fleet-collect/🔌️real/🟦️.ts"),{landOverlayBaseV1}=await import("../../../../🚉️land/🏠️overlay-base/🟦️.ts");
 const root=fresh(),environment={SEMIO_LAND_CACHE:join(root,"land")},base=landOverlayBaseV1(root,environment),present=made(rows.filter(row=>row.mounts===undefined));
 expect(base.startsWith(root)).toBe(true);
 const built=present.map(row=>build(base,row)),sizes=oracle([],present.map((row,index)=>({path:built[index]!,mounts:[]}))).surveys;
 const removed=verdicts(present,process.platform==="win32"?["aged","open-handle"]:["aged"]),bytes=present.reduce((sum,row,index)=>removed.includes(row.name)?sum+sizes[index]!.bytes:sum,0);
 const collect=realFleetCollectorsV1({root,environment}).overlays!;
 for(const dryRun of[true,false]){
  const out=await collect({dryRun,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
  expect(out.items?.map(row=>row.path).sort()).toEqual(removed);
  expect(out.bytes).toBe(bytes);
  for(const kept of out.keptItems??[])expect(kept.reason).toBe(present.find(row=>row.name===kept.path)!.verdict);
  for(const[index,row]of present.entries())expect(existsSync(built[index]!),row.name).toBe(dryRun||!removed.includes(row.name));
 }
 expect(existsSync(join(base,"x","p","cache.sparseimage"))).toBe(true);
},120_000);

test("the automatic disk recovery of overlays keeps partitions, fresh and used folders",async()=>{
 const{realDiskWritersV1}=await import("../../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts");
 const home=fresh(),base=join(home,".l","aaaa"),present=made(rows.filter(row=>row.mounts===undefined));
 const built=present.map(row=>build(base,row));
 const fillers=vector.fillers.map(name=>`st-${name}-0a1b2c`);
 for(const name of fillers)build(base,{name,files:[{path:"a",bytes:1,ageHours:0},{path:".land-overlay",bytes:1,ageHours:0}],verdict:"young"});
 const writer=realDiskWritersV1({workspace:home,home,tmp:home,uid:501,environment:{},now:()=>Date.now(),alive:()=>false}).find(row=>row.row.id==="land-overlays")!;
 expect(await writer.measure()).toBe(oracle([],[{path:join(home,".l"),mounts:[]}]).surveys[0]!.bytes);
 await writer.collect!({needBytes:1});
 const removed=verdicts(present,process.platform==="win32"?["aged","open-handle"]:["aged"]);
 for(const[index,row]of present.entries())expect(existsSync(built[index]!),row.name).toBe(!removed.includes(row.name));
 for(const name of fillers)expect(readdirSync(base)).toContain(name);
},120_000);

test("fleet overlay dry-run respects the stage writer beside aged directories",async()=>{
 const {Database}=await import("bun:sqlite"),{stageOverlayLockV1}=await import("../../../../🚉️land/🎭️stage-run/🟦️.ts"),{landOverlayBaseV1}=await import("../../../../🚉️land/🏠️overlay-base/🟦️.ts"),{realFleetCollectorsV1}=await import("../../../../🧺️fleet-collect/🔌️real/🟦️.ts");
 const root=fresh(process.env.SEMIO_TEST_ARTIFACT_DIR),environment={SEMIO_LAND_CACHE:join(root,"land")},base=landOverlayBaseV1(root,environment),rows=vector.stageWriters;
 expect(base.startsWith(root)).toBe(true);
 using db=new Database(":memory:");
 const kept=rows.filter(row=>{
  const expected=Boolean((db.query("select ? and ? in (?, ? || '.real') as kept").get(row.locked?1:0,row.name,row.stem,row.stem) as {kept:number}).kept);
  expect(expected,row.name).toBe(row.kept);
  return expected;
 });
 for(const row of rows)build(base,{name:row.name,files:[{path:".land-overlay",bytes:1,ageHours:vector.folderAgeHours}],verdict:"aged"});
 const releases=[...new Set(rows.filter(row=>row.locked).map(row=>row.stem))].map(stem=>stageOverlayLockV1(join(base,stem)));
 try{
  const collect=realFleetCollectorsV1({root,environment}).overlays!;
  const preview=await collect({dryRun:true,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
  const eligible=rows.filter(row=>!row.kept);
  const bytes=oracle([],eligible.map(row=>({path:join(base,row.name),mounts:[]}))).surveys.reduce((sum,row)=>sum+row.bytes,0);
  expect(preview.items?.map(row=>row.path)).toEqual(eligible.map(row=>row.name));
  expect(preview.keptItems?.filter(row=>kept.some(item=>item.name===row.path)).map(row=>[row.path,row.reason])).toEqual(kept.map(row=>[row.name,"protected"]));
  expect(preview.bytes).toBe(bytes);
  for(const row of rows)expect(existsSync(join(base,row.name)),row.name).toBe(true);
 }finally{for(const release of releases)release();}
},60_000);
