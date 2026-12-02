/** 💽️ Law: a tool is refused before its download when the volume cannot hold its declared peak plus the reserve, with the megabytes needed and free in both languages; an unreadable volume is told and not refused; download areas abandoned by a killed run are found, measured and removed, a fresh area and every other directory stay, and nothing outside the tools partition is touched. */
import {expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {TOOL_SETUP_V1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {TOOL_DISK_POLICY_V1,ToolDiskShortV1,checkToolDiskV1,measureToolTemporaryV1,sweepToolTemporaryV1,systemToolTemporaryPortsV1,toolDiskNeedV1,toolTemporaryAreasV1,type ToolTemporaryEntryV1,type ToolTemporaryPortsV1} from "../🟦️.ts";

setDefaultTimeout(30000);
const python=testPythonV1(),here=import.meta.dir,signal=new AbortController().signal;
const facts=(megabytes:number)=>({known:true as const,availableBytes:megabytes*1048576,totalBytes:undefined,freeInodes:null,source:"statfs" as const});

test("the oracle in Python agrees with the table on every need, every refusal decision and every stale area",async()=>{
 if(python===null)throw new Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({policy:join(here,"../🧬️schema/🔣️.json"),needs:fixture.needs,checks:fixture.checks,areas:fixture.areas}),encoding:"utf8"});
 if(run.status!==0)throw new Error(run.stderr);
 const oracle=JSON.parse(run.stdout) as {needs:{peak:number;needed:number}[];checks:boolean[];areas:boolean[]};
 expect(oracle.needs).toEqual(fixture.needs.map(row=>({peak:row.peak,needed:row.needed})));
 fixture.needs.forEach(row=>expect(toolDiskNeedV1(row.tool)).toEqual({peak:row.peak,reserve:2048,needed:row.needed}));
 expect(oracle.checks).toEqual(fixture.checks.map(row=>row.short));
 fixture.checks.forEach(row=>{
  const outcome=()=>checkToolDiskV1(row.tool,"/tools",()=>undefined,()=>facts(row.availableMegabytes));
  if(row.short)expect(outcome).toThrow(ToolDiskShortV1);else expect(outcome).not.toThrow();
 });
 expect(oracle.areas).toEqual(fixture.areas.map(row=>row.removed));
 for(const row of fixture.areas){
  const tree=fakeTree({"/t":[entry(row.name,"directory",0,row.ageSeconds)],["/t/"+row.name]:[entry("f","file",1,row.ageSeconds)]});
  expect((await sweepToolTemporaryV1("/t",tree,signal)).count,JSON.stringify(row)).toBe(row.removed?1:0);
 }
});

test("every tool of the table declares its peak, and a declared tool is a tool of the table",()=>{
 const ids=TOOL_SETUP_V1.tools.map(row=>row.id).sort();
 expect(Object.keys(TOOL_DISK_POLICY_V1.peakMegabytes).sort()).toEqual(ids);
 for(const megabytes of Object.values(TOOL_DISK_POLICY_V1.peakMegabytes))expect(megabytes).toBeGreaterThan(0);
 expect(TOOL_DISK_POLICY_V1.reserveMegabytes).toBeGreaterThan(0);
});

test("a short volume is refused with the megabytes needed and free in both languages before anything is downloaded",()=>{
 const failure=(()=>{try{checkToolDiskV1("rust","C:\\semio\\.cache\\b\\t",()=>undefined,()=>facts(12288-12000));}catch(error){return error as ToolDiskShortV1;}})()!;
 expect(failure).toBeInstanceOf(ToolDiskShortV1);expect(failure.name).toBe("ToolDiskShort");
 expect(failure.texts.en).toContain("rust");expect(failure.texts.en).toContain("6144 MB are needed (4096 MB at the peak of the tool plus 2048 MB that stay free), 288 MB are free below C:\\semio\\.cache\\b\\t");
 expect(failure.texts.de).toContain("6144 MB werden gebraucht (4096 MB im Höchststand des Werkzeugs plus 2048 MB, die frei bleiben), 288 MB sind unter C:\\semio\\.cache\\b\\t frei");
 expect(failure.texts.en).not.toBe(failure.texts.de);
});

test("an unreadable volume is told in both languages and is not a refusal",()=>{
 const lines:string[]=[];
 checkToolDiskV1("go","/tools",line=>lines.push(line),()=>({known:false,reason:"unreadable",detail:"EIO"}));
 expect(lines).toHaveLength(2);expect(lines[0]).toContain("cannot be read (unreadable); go is set up without the check");expect(lines[1]).toContain("nicht lesbar (unreadable); go wird ohne die Prüfung eingerichtet");
});

const fakeTree=(rows:Readonly<Record<string,readonly ToolTemporaryEntryV1[]>>,now=10_000_000):ToolTemporaryPortsV1&{removed:string[]}=>{
 const removed:string[]=[];
 return{removed,now:()=>now,list:async path=>{const row=rows[path.replaceAll("\\","/")];if(row===undefined)throw new Error("ENOENT");return row;},remove:async path=>{removed.push(path);}};
};
const entry=(name:string,kind:ToolTemporaryEntryV1["kind"],bytes:number,ageSeconds:number,now=10_000_000):ToolTemporaryEntryV1=>({name,kind,bytes,modifiedMs:now-ageSeconds*1000});

test("download areas are found below the partition, measured and swept by age: a fresh one stays, an abandoned one goes, other directories are never touched",async()=>{
 const rows={
  "/t":[entry("native","directory",0,99999),entry(".prepare-old","directory",0,7200),entry("bun","directory",0,10)],
  "/t/native":[entry("go","directory",0,5),entry(".prepare-fresh","directory",0,5)],
  "/t/native/go":[],
  "/t/bun":[],
  "/t/.prepare-old":[entry("archive.zip","file",3*1048576,7200),entry("extracted","directory",0,7300)],
  "/t/.prepare-old/extracted":[entry("a","file",1048576,7300)],
  "/t/native/.prepare-fresh":[entry("archive.zip","file",2*1048576,5)]
 };
 const ports=fakeTree(rows),lines:string[]=[];
 const areas=await toolTemporaryAreasV1("/t",ports,signal);
 expect(areas.map(area=>[area.path.replaceAll("\\","/"),area.bytes]).sort()).toEqual([["/t/.prepare-old",4*1048576],["/t/native/.prepare-fresh",2*1048576]]);
 expect(await measureToolTemporaryV1("/t",ports,signal)).toBe(6*1048576);
 const swept=await sweepToolTemporaryV1("/t",ports,signal,line=>lines.push(line));
 expect(swept).toEqual({count:1,bytes:4*1048576});expect(ports.removed.map(path=>path.replaceAll("\\","/"))).toEqual(["/t/.prepare-old"]);
 expect(lines).toEqual(["Removed 1 abandoned download area(s) of earlier runs (4 MB) below /t.","1 verlassene(n) Downloadbereich(e) früherer Läufe (4 MB) unter /t entfernt."]);
});

test("the walk is bounded by depth and entries, a cancelled signal stops it and a directory that cannot be listed is skipped",async()=>{
 const deep:Record<string,readonly ToolTemporaryEntryV1[]>={"/t":[entry("a","directory",0,1)],"/t/a":[entry("b","directory",0,1)],"/t/a/b":[entry("c","directory",0,1)],"/t/a/b/c":[entry("d","directory",0,1)],"/t/a/b/c/d":[entry("e","directory",0,1)],"/t/a/b/c/d/e":[entry(".prepare-deep","directory",0,1)],"/t/a/b/c/d/e/.prepare-deep":[]};
 expect(await toolTemporaryAreasV1("/t",fakeTree(deep),signal)).toEqual([]);
 const broken=fakeTree({"/t":[entry("gone","directory",0,1),entry(".prepare-x","directory",0,1)],"/t/.prepare-x":[entry("f","file",5,1)]});
 expect((await toolTemporaryAreasV1("/t",broken,signal)).map(area=>area.bytes)).toEqual([5]);
 const cancelled=new AbortController();cancelled.abort(new Error("stop"));
 await expect(toolTemporaryAreasV1("/t",broken,cancelled.signal)).rejects.toThrow("stop");
});

test("the system ports remove only an abandoned area of a real directory, keep a fresh one and the installed tools, and never follow a link",async()=>{
 const root=mkdtempSync(join(tmpdir(),"tool-disk-"));
 try{
  mkdirSync(join(root,"native","go"),{recursive:true});writeFileSync(join(root,"native","go","go"),"installed");
  const stale=join(root,"native",".prepare-stale"),fresh=join(root,".prepare-fresh");
  mkdirSync(stale,{recursive:true});writeFileSync(join(stale,"archive.zip"),"x".repeat(2048));mkdirSync(fresh);writeFileSync(join(fresh,"archive.zip"),"y");
  const old=new Date(Date.now()-2*3600*1000);utimesSync(join(stale,"archive.zip"),old,old);utimesSync(stale,old,old);
  const ports=systemToolTemporaryPortsV1();
  expect(await measureToolTemporaryV1(root,ports,signal)).toBe(2049);
  expect((await sweepToolTemporaryV1(root,ports,signal)).count).toBe(1);
  expect([existsSync(stale),existsSync(fresh),existsSync(join(root,"native","go","go"))]).toEqual([false,true,true]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
