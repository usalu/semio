/** 🧯️ Law: while `self-reinstall` or `native` is held, the environment of `repo land` and `repo stage` carries the opt-out, so every child inherits it, one started asynchronously without an explicit environment and one given `process.env` alike; with no hold nothing changes.
 * @see ../../🧯️brake/🟦️.ts */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {machineStateDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {BUILD_HOLDS_PROTOCOL_V1 as P} from "../../../✋️holds/🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";
import {runStageCliV1} from "../../🎭️stage-run/⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Case=(typeof fixture)["cases"][number];
const checkout=async(row:Case,run:(root:string)=>unknown)=>{
 const root=mkdtempSync(join(tmpdir(),"semio-land-brake-")),write=(file:string,value:unknown)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),JSON.stringify(value));};
 const saved=[process.env.SEMIO_REPO_SELF_REINSTALL,process.env[P.brakeMarker]];delete process.env.SEMIO_REPO_SELF_REINSTALL;delete process.env[P.brakeMarker];
 try{
  if(row.machine!==null)write(join(...P.machineFile),row.machine);
  if(row.holds!==null)write(P.file,row.holds);
  return await run(root);
 }finally{
  for(const [at,name] of ["SEMIO_REPO_SELF_REINSTALL",P.brakeMarker].entries())if(saved[at]===undefined)delete process.env[name];else process.env[name]=saved[at];
  rmSync(root,{recursive:true,force:true});
 }
};
const print=["-e","process.stdout.write(String(process.env.SEMIO_REPO_SELF_REINSTALL))"];
const inherited=async():Promise<string>=>{
 const later=new Promise<string>(done=>{let out="";const child=spawn(process.execPath,print);child.stdout.on("data",chunk=>{out+=chunk;});child.on("close",()=>done(out));});
 const now=spawnSync(process.execPath,print,{encoding:"utf8",env:{...process.env}}).stdout;
 expect(now).toBe(await later);
 return now;
};
const private_=machineStateDirectoryV1()!==undefined;

test("the independent oracle agrees with the fixture",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.cases)test.skipIf(private_)(row.name,async()=>{
 const {landBrakeV1}=await import("../../🧯️brake/🟦️.ts");
 await checkout(row,async root=>{
  const brake=landBrakeV1(root,row.environment);
  expect(brake.environment).toEqual(row.expected);
  expect(await inherited()).toBe("SEMIO_REPO_SELF_REINSTALL_HELD" in row.expected?"off":"undefined");
  brake.release();
  expect(await inherited()).toBe("undefined");
 });
});

test.skipIf(private_)("repo land and repo stage keep the brake on while they run and take it off again",async()=>{
 const row=fixture.cases.find(found=>found.name==="only native held brakes")!;
 for(const command of [runLandCliV1,runStageCliV1])await checkout(row,async root=>{
  const seen:Promise<string>[]=[];
  await (command as typeof runStageCliV1)(root,["--language","en"],{PATH:"/bin"},()=>{},{notice:()=>{seen.push(inherited());}});
  expect(await Promise.all(seen)).toEqual(["off"]);
  expect(await inherited()).toBe("undefined");
 });
});
