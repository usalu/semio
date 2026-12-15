/** 🪜️ Contract: every child the owned spawner adopts is a build process and runs in the `background` class (nice 10; macOS Background through `taskpolicy -b`; Linux idle input/output through `ionice -c 3`); a refused call never stops the child; the one declaration agrees with an independent JSON-schema implementation. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {getPriority} from "node:os";
import {fileURLToPath} from "node:url";
import {withProvisionedPythonV1} from "../../🏗️build/🧰️toolchains/🟦️.ts";
import {adoptOwnedChildV1} from "../../🪓️termination/🪢️adopt/🟦️.ts";
import {buildPriorityV1,lowerBuildChildV1,type BuildPriorityPortsV1} from "../🟦️.ts";

const schemaPath=fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url)),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const ports=(platform:string,facts:{set?:()=>void;run?:()=>number|null}={}):BuildPriorityPortsV1&{calls:string[]}=>{
 const calls:string[]=[];
 return {calls,platform,pid:4242,set:value=>{calls.push(`set ${value}`);facts.set?.();},run:(command,args)=>{calls.push(`run ${command} ${args.join(" ")}`);return facts.run===undefined?0:facts.run();}};
};

test("the build role is the background class, as an independent JSON-schema implementation reads it",()=>{
 const run=spawnSync(withProvisionedPythonV1(process.env,fileURLToPath(import.meta.url)).SEMIO_PYTHON??"python3",[oracle,schemaPath],{encoding:"utf8"});
 expect(run.status).toBe(0);
 const result=JSON.parse(run.stdout) as {problems:string[];role:string;nice:number};
 expect(result.problems).toEqual([]);
 expect({role:result.role,nice:result.nice}).toEqual({role:buildPriorityV1.name,nice:buildPriorityV1.facts.nice});
 expect(buildPriorityV1.name).toBe("background");expect(buildPriorityV1.facts.nice).toBe(10);
});

test("each platform gets the calls the independent plan names: nice everywhere, taskpolicy on macOS, ionice idle on Linux, nothing more on Windows",()=>{
 const plan=JSON.parse(spawnSync(withProvisionedPythonV1(process.env,fileURLToPath(import.meta.url)).SEMIO_PYTHON??"python3",[oracle,schemaPath],{encoding:"utf8"}).stdout).plan as Record<string,(string|number)[][]>;
 for(const platform of ["darwin","linux","win32"]){
  const fake=ports(platform);lowerBuildChildV1(fake);
  expect(fake.calls).toEqual(plan[platform]!.map(step=>step[0]==="set"?`set ${step[1]}`:`run ${step[1]} ${step.slice(2).join(" ")} 4242`));
 }
});

test("a refused call is reported and never stops the child or the remaining calls",()=>{
 const fake=ports("linux",{set:()=>{throw Error("EACCES");},run:()=>null});
 const result=lowerBuildChildV1(fake);
 expect(result.outcome).toBe("refused");expect(result.reason).toContain("EACCES");expect(fake.calls).toEqual(["set 10","run ionice -c 3 -p 4242"]);
 expect(lowerBuildChildV1(ports("linux",{run:()=>1})).outcome).toBe("refused");
});

test("a child adopted by the owned spawner runs at the background nice value, and the adopting process keeps its own",()=>{
 if(process.platform==="win32")return;
 const before=getPriority(process.pid),child=Bun.spawn([process.execPath,"-e","setInterval(()=>{},1000)"],{stdio:["ignore","ignore","ignore"]});
 try{
  const unreap=adoptOwnedChildV1(child.pid);
  expect(getPriority(child.pid)).toBe(buildPriorityV1.facts.nice);expect(getPriority(process.pid)).toBe(before);
  unreap();
 }finally{child.kill();}
});
