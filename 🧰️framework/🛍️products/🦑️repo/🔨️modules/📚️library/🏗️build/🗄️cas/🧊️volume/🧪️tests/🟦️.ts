/** 🧊️ Contract: the host store is a plain directory on every platform with a meter budget; the plan of every observed root equals the independent Python oracle, the observation never follows links, creating the root is the only effect and a request beyond the budget is refused. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {CAS_VOLUME_PROTOCOL_V1,casVolumePlanV1,casVolumeTextV1,createCasVolumeMeterV1,ensureCasVolumeV1,observeCasVolumeV1,type CasVolumeFactsV1} from "../🟦️.ts";
import {createCasStoreV1} from "../../🗃️store/🟦️.ts";

const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {facts:CasVolumeFactsV1[];plans:unknown[];budget:{id:string;capacityBytes:number;requestBytes:number;accepted:boolean}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {plans:unknown[];budget:boolean[]};
const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"cas-volume-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const ports=(lines:string[]=[])=>({say:(line:string)=>lines.push(line),signal:new AbortController().signal});

test("the store refuses a file or symlink as its root",()=>{
 const base=directory(),file=join(base,"file"),link=join(base,"link");
 writeFileSync(file,"x");symlinkSync(base,link);
 for(const root of [file,link])expect(()=>createCasStoreV1({root})).toThrow(casVolumeTextV1("unsafe-root",{root}));
});

test("the plan of every fact equals the authored table and the independent oracle",()=>{
 expect(run.status,run.stderr).toBe(0);
 fixture.facts.forEach((facts,index)=>{const plan=casVolumePlanV1(facts);expect({...plan,actions:[...plan.actions]},JSON.stringify(facts)).toEqual(fixture.plans[index]);expect(oracle.plans[index]).toEqual(fixture.plans[index]);});
});

test("the observation reads an absent root, a directory and a link or file without following or touching them",()=>{
 const base=directory(),root=join(base,"cas");
 expect(observeCasVolumeV1(root)).toEqual({root:"absent"});
 mkdirSync(root);expect(observeCasVolumeV1(root)).toEqual({root:"directory"});
 const link=join(base,"link");symlinkSync(root,link);expect(observeCasVolumeV1(link)).toEqual({root:"other"});
 const file=join(base,"file");writeFileSync(file,"x");expect(observeCasVolumeV1(file)).toEqual({root:"other"});
});

test("ensuring creates the plain directory once, says it in both languages and leaves a foreign path alone",async()=>{
 const base=directory(),root=join(base,"nested","cas"),lines:string[]=[];
 expect((await ensureCasVolumeV1(root,ports(lines))).outcome).toBe("change");expect(existsSync(root)).toBe(true);
 expect(lines.every(line=>line.includes(" / "))).toBe(true);expect(lines.at(-1)).toContain("GiB");
 lines.length=0;expect((await ensureCasVolumeV1(root,ports(lines))).outcome).toBe("ready");
 const file=join(base,"file");writeFileSync(file,"x");lines.length=0;
 expect((await ensureCasVolumeV1(file,ports(lines))).refusal).toBe("unsafe-root");expect(lines.join("\n")).toContain(casVolumeTextV1("unsafe-root",{root:file}));
 await expect(ensureCasVolumeV1(join(base,"aborted"),{say:()=>undefined,signal:AbortSignal.abort()})).rejects.toBeDefined();expect(existsSync(join(base,"aborted"))).toBe(false);
});

test("the meter admits requests up to the budget of the directory and refuses beyond it, equal to the oracle",async()=>{
 const root=directory();
 fixture.budget.forEach((row,index)=>expect(oracle.budget[index],row.id+" (oracle)").toBe(row.accepted));
 for(const row of fixture.budget){
  const meter=createCasVolumeMeterV1(root,row.capacityBytes);
  let accepted=true;try{await meter.admit({mode:"reserve",requestBytes:row.requestBytes});}catch{accepted=false;}
  expect(accepted,row.id).toBe(row.accepted);
 }
 expect(CAS_VOLUME_PROTOCOL_V1.budget.meter).toBe("native-directory");
});
