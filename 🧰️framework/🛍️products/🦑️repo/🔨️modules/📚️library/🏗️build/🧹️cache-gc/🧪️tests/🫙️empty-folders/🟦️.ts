/** 🫙️ Contract: a collection removes of the unknown entries of every cache root only the wholly empty, old, unmounted folder trees and names all others with size and age, marked when they hold a build output tag. Equals an independent Python model. The ledger of this test lies wholly inside a temporary folder.
 * @see ./🔣️.json, ./🐍️.py, ../../🪨️unknown/🟦️.ts */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {expect,test} from "bun:test";
import {cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";
import {removeEmptyUnknownFolderV1} from "../../🪨️unknown/🟦️.ts";
import {cacheRootDirectoryV1,cacheRootIdsV1,readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const DAY=86_400_000,root=(directory:string)=>({directory,maximumBytes:1,undeclaredUnusedAgeMs:fixture.limitDays*DAY,undeclaredQuietMs:0,ignored:[]});
const ledger=readCacheLedgerV1({version:1,roots:{repository:root("repository-cache"),native:root("native-cache"),rust:root("compiler-cache")},areas:[{id:"t",root:"native",kind:"tree",directory:"declared",budget:{bytes:1},collect:{unusedAgeMs:DAY,quietMs:0,custody:"quiet"},writers:["fixture"],purpose:{en:"fixture",de:"fixture"}}],retirements:[]},{});

test.skipIf(process.platform==="win32")("only wholly empty old unmounted folders of any root go; the rest is named in both languages",async()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as {removed:string[];named:string[];marked:string[]},old=new Date(Date.now()-fixture.ageDays*DAY);
 for(const language of ["en","de"] as const)for(const dryRun of [true,false]){
  const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"empty-")),lines:string[]=[],mounts:string[]=[];
  try{
   const bases=cacheRootIdsV1(ledger).map(id=>cacheRootDirectoryV1(workspace,ledger,id));
   expect(bases.every(base=>!relative(workspace,base).startsWith(".."))).toBe(true);
   for(const base of bases)for(const row of fixture.entries){
    for(const folder of row.folders)mkdirSync(join(base,folder),{recursive:true});
    for(const file of row.files){mkdirSync(dirname(join(base,file)),{recursive:true});writeFileSync(join(base,file),(row as {tag?:string}).tag??"x");}
    for(const link of row.links)symlinkSync(workspace,join(base,link));
    if(row.mounted)mounts.push(join(base,row.folders[0]!));
    if(!row.young)for(const path of [...row.files,...row.folders.flatMap(folder=>folder.split("/").map((_,at,parts)=>parts.slice(0,parts.length-at).join("/")))])utimesSync(join(base,path),old,old);
   }
   const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now(),progress:async()=>{},exclusive:async()=>({release(){}}),mountPoints:async()=>mounts});
   await collectCacheV1(workspace,ledger,{dryRun},ports,{language,write:line=>lines.push(line)},{});
   for(const [at,id] of cacheRootIdsV1(ledger).entries()){
    const label=`${id} ${language} dry=${dryRun}`,says=(name:string,text:string)=>lines.filter(line=>line.includes(`${id}:${name}`)&&line.includes(text));
    for(const name of expected.removed){
     expect(existsSync(join(bases[at]!,name)),`${label} ${name}`).toBe(dryRun);
     expect(says(name,language==="en"?(dryRun?"Would remove the empty folder":"Removed the empty folder"):(dryRun?"Würde den leeren":"Leeren, nicht")),`${label} ${name}`).toHaveLength(1);
    }
    for(const name of expected.named){
     expect(existsSync(join(bases[at]!,name)),`${label} ${name}`).toBe(true);
     const line=lines.filter(line=>line.includes(`${id}:${name} (`));
     expect(line,`${label} ${name}`).toHaveLength(1);
     expect(line[0]!.includes(language==="en"?", marked as build output)":", als Build-Ausgabe markiert)"),`${label} ${name}`).toBe(expected.marked.includes(name));
    }
   }
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
},60_000);

for(const [at,row] of fixture.shortRoot.entries())test.skipIf(process.platform==="win32")(`below the short root a name that begins with a dot is never removed: ${row.case}`,async()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(oracle.status,oracle.stderr).toBe(0);
 expect((JSON.parse(oracle.stdout) as {shortRoot:boolean[]}).shortRoot[at]).toBe(row.removed);
 const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"short-root-")),old=new Date(Date.now()-fixture.ageDays*DAY),lines:string[]=[];
 const short=readCacheLedgerV1({version:1,roots:{repository:root("repository-cache"),native:root("native-cache"),rust:root("compiler-cache"),host:root("home/.l")},areas:[{id:"t",root:"native",kind:"tree",directory:"declared",budget:{bytes:1},collect:{unusedAgeMs:DAY,quietMs:0,custody:"quiet"},writers:["fixture"],purpose:{en:"fixture",de:"fixture"}}],retirements:[]},{});
 try{
  const base=cacheRootDirectoryV1(workspace,short,"host"),top=row.folders[0]!.split("/")[0]!;
  expect(relative(workspace,base).startsWith("..")).toBe(false);
  for(const folder of row.folders){mkdirSync(join(base,folder),{recursive:true});const parts=folder.split("/");for(let end=parts.length;end>0;end--)utimesSync(join(base,...parts.slice(0,end)),old,old);}
  const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now(),progress:async()=>{},exclusive:async()=>({release(){}}),mountPoints:async()=>[]});
  await collectCacheV1(workspace,short,{dryRun:false},ports,{language:"en",write:line=>lines.push(line)},{});
  for(const folder of row.folders)expect(existsSync(join(base,folder))).toBe(!row.removed);
  expect(lines.filter(line=>line.includes(row.removed?`Removed the empty folder the cache ledger does not name: host:${top}`:`host:${top} (`))).toHaveLength(1);
 }finally{rmSync(workspace,{recursive:true,force:true});}
},60_000);

test.skipIf(process.platform==="win32")("an unreadable mount table keeps even an empty folder",async()=>{
 const folder=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"empty-"));
 try{
  mkdirSync(join(folder,"a"));
  expect(await removeEmptyUnknownFolderV1(folder,{mounts:undefined,olderThanMs:0,nowMs:Date.now()+DAY,dryRun:false})).toBe("kept");
  expect(existsSync(join(folder,"a"))).toBe(true);
 }finally{rmSync(folder,{recursive:true,force:true});}
});
