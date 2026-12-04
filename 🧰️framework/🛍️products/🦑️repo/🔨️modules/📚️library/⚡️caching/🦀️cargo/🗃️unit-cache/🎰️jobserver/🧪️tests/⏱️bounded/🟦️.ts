import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {boundedRunFailureV1,boundedRunV1} from "../🦀️probe/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

/** ⏳️ A bounded run answers within its bound whatever its children do: a hanging child, and a descendant that outlives its parent holding the output pipes, are killed with their process group and named; an independent Python reading of the process table confirms nobody is left. */
const python=testPythonV1()??"python3";
const alive=(pid:number)=>spawnSync(python,["-I","-c","import os,sys\ntry:\n os.kill(int(sys.argv[1]),0)\n print('alive')\nexcept ProcessLookupError:\n print('gone')",String(pid)],{encoding:"utf8"}).stdout.trim()==="alive";
const gone=async(pid:number)=>{for(let attempt=0;attempt<150&&alive(pid);attempt++)await Bun.sleep(20);return !alive(pid);};
const directory=()=>mkdtempSync(join(tmpdir(),"bounded-"));
const pidOf=async(file:string)=>{for(let attempt=0;attempt<100&&!existsSync(file);attempt++)await Bun.sleep(20);return Number(readFileSync(file,"utf8").trim());};

test("a hanging child is killed with its group at the bound and named in both languages",async()=>{
 const root=directory(),pidFile=join(root,"pid");
 const run=await boundedRunV1("/bin/sh",["-c",`sleep 300 & echo $! > ${pidFile}; wait`],{milliseconds:1500});
 expect(run.timedOut).toBe(true);expect(run.milliseconds).toBeGreaterThanOrEqual(1500);expect(run.milliseconds).toBeLessThan(8000);
 expect(await gone(await pidOf(pidFile)),"the grandchild is gone").toBe(true);
 const text=boundedRunFailureV1("probe",run,1500);expect(text).toContain("did not finish within 1500 ms");expect(text).toContain("endete nicht innerhalb von 1500 ms");
},30_000);

test("a descendant that outlives its parent and holds the pipes does not hold the answer back",async()=>{
 const root=directory(),pidFile=join(root,"pid");
 const run=await boundedRunV1("/bin/sh",["-c",`sleep 300 & echo $! > ${pidFile}; echo done; exit 0`],{milliseconds:20_000});
 expect(run.timedOut).toBe(false);expect(run.status).toBe(0);expect(run.stdout.trim()).toBe("done");expect(run.milliseconds).toBeLessThan(8000);expect(run.descendants).toBe(1);
 expect(await gone(await pidOf(pidFile)),"the descendant is gone").toBe(true);
},30_000);

test("a finished child answers its status and output untouched",async()=>{
 const run=await boundedRunV1("/bin/sh",["-c","echo out; echo err >&2; exit 3"],{milliseconds:20_000});
 expect(run).toMatchObject({status:3,signal:null,timedOut:false,descendants:0});expect(run.stdout.trim()).toBe("out");expect(run.stderr.trim()).toBe("err");
 const text=boundedRunFailureV1("probe",run,20_000);expect(text).toContain("ended with status 3");expect(text).toContain("endete mit Status 3");
 writeFileSync(join(directory(),"unused"),"");
},30_000);
