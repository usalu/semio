/** 🪨️ Contract: no collection removes anything below any cache root that the ledger does not name, whatever its age and however little room is left; it names each with size and age in English and German. Declared units and retired roots go as before. Equals an independent Python model.
 * @see ./🔣️.json, ./🐍️.py, ../../🏃️runner/🟦️.ts */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {expect,test} from "bun:test";
import {cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";
import {readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const DAY=86_400_000,purpose={en:"fixture",de:"fixture"};
const area=(id:string,directory:string)=>({id,root:"native",kind:"tree",directory,budget:{bytes:1},collect:{unusedAgeMs:DAY,quietMs:0,custody:"quiet"},writers:["fixture"],purpose});
const ledger=readCacheLedgerV1({version:1,roots:{repository:{directory:"r/cache",maximumBytes:1,undeclaredUnusedAgeMs:DAY,undeclaredQuietMs:0,ignored:[]},native:{directory:".cache",maximumBytes:3,undeclaredUnusedAgeMs:DAY,undeclaredQuietMs:0,ignored:[]},rust:{directory:".r",maximumBytes:0,undeclaredUnusedAgeMs:DAY,undeclaredQuietMs:0,ignored:[]}},areas:[area("t","t"),area("inputs","f/inputs"),area("tools","b/t")],retirements:[{root:"native",directory:"gone",quietMs:0,reason:purpose}]},{});
const directoryOf={native:".cache",rust:".r"} as const,location=(workspace:string,row:{root:string;path:string})=>join(workspace,directoryOf[row.root as keyof typeof directoryOf],...row.path.split("/"));

test("a year-old unknown entry below the checkout cache stays and is named under every way of collecting",async()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as {removed:string[];named:string[]}[];
 for(const [at,mode] of fixture.modes.entries())for(const language of ["en","de"] as const){
  const workspace=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"unknown-stays-")),lines:string[]=[],old=new Date(Date.now()-fixture.ageDays*DAY);
  try{
   for(const row of fixture.entries){
    const directory=location(workspace,row),file=join(directory,"file");mkdirSync(directory,{recursive:true});writeFileSync(file,"x".repeat(2048));
    for(const path of [file,directory,dirname(directory)])utimesSync(path,old,old);
   }
   const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now()+60_000,progress:async()=>{},exclusive:async()=>({release(){}}),mountPoints:async()=>[]});
   const request=mode.request as Readonly<{dryRun?:boolean;only?:string[];reclaimBytes?:number;reclaimFiles?:number;machine?:{totalBytes:number;source:"environment"}}>;
   const result=await collectCacheV1(workspace,ledger,{dryRun:request.dryRun===true,...request.only?{only:new Set(request.only)}:{},...request.reclaimBytes?{reclaimBytes:request.reclaimBytes,reclaimFiles:request.reclaimFiles!}:{},...request.machine?{machine:request.machine}:{}},ports,{language,write:line=>lines.push(line)},{});
   const label=`${mode.name} (${language})`,removed=fixture.entries.filter(row=>!existsSync(location(workspace,row))).map(row=>`${row.root}:${row.path}`).sort();
   expect(removed,label).toEqual(expected[at]!.removed);
   for(const path of expected[at]!.named){
    const line=lines.filter(line=>line.includes(path+" ("));
    expect(line,`${label} ${path}`).toHaveLength(1);
    expect(line[0],label).toContain(language==="en"?"so no program deletes it":"deshalb löscht ihn kein Programm");
    expect(line[0],label).toMatch(language==="en"?/unused for 87\d\d h\)/u:/seit 87\d\d h unbenutzt\)/u);
    expect(line[0],label).not.toMatch(/\brm\b|rmdir|repo cache/u);
    expect(line[0],label).toMatch(/\d+(\.\d+)? (B|KiB|MiB)/u);
   }
   expect(result.removed.filter(row=>row.target==="native:undeclared"),label).toEqual([]);
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
},60_000);
