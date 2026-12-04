/** ⏳️ Law: a test file that waited past the capacity bound and did not run is not a failure of a landing. The tests gate reports it expired and unverified (reason capacity), the landing exits 3 (retry later) like a queued one and applies nothing, a real failure still outranks it, and both languages say so. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,validateLandDocumentV1,type LandPolicyV1} from "../../🟦️.ts";
import {landTestFilesV1,landTestRowsV1} from "../../🔬️gates/🟦️.ts";
import {landResultProblemsV1,landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {landRetryLaterV1,renderLandResultV1} from "../../⌨️command/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),result=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Result"});
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-capacity-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
const waiting="[capacity] waiting 12s for test-file: memory pressure is raised";
const document=(files:readonly Record<string,unknown>[],status:string)=>JSON.stringify({version:1,status,files},null,2).split("\n");
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const env=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts","export const a=1;\n");write(root,"lib/🧪️tests/🟦️.ts","x");
 landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);write(join(stage,"tree"),"lib/a.ts","export const a=2;\n");
 return {root,limits,cache,stage};
};
const request=(stage:string)=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T"},language:"en" as const,environment:{} as NodeJS.ProcessEnv});

test("a file the runner reports not run for capacity is expired, never a failure, and the runner is given what is left of the gate's capacity deadline as its own wait bound",scratch(async directory=>{
 const rows=landTestRowsV1({files:[{file:"a.ts",status:"passed"},{file:"b.ts",status:"not-run",notRun:"capacity",error:waiting},{file:"c.ts",status:"not-run"}]},policy as never);
 expect(rows.expired).toEqual([{file:"b.ts",holder:waiting}]);expect(rows.failures.map(row=>row.file)).toEqual(["c.ts"]);
 const given:unknown[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,out:(line:string)=>void,ports:unknown)=>{
  given.push(ports);
  const file=args.at(-1)!;
  for(const line of document([file==="late.ts"?{file,status:"not-run",notRun:"capacity",error:waiting,seconds:0}:{file,status:"passed",seconds:1}],file==="late.ts"?"incomplete":"passed"))out(line);
  return file==="late.ts"?3:0;
 }) as unknown as NonNullable<Parameters<typeof landTestFilesV1>[1]>["run"];
 const outcome=await landTestFilesV1({overlay:directory,files:["ok.ts","late.ts","next.ts"]},{run,grantWait:{deadlineMilliseconds:4500}});
 expect(outcome.expired).toEqual([{file:"late.ts",holder:waiting}]);expect(outcome.failures).toEqual([]);expect(outcome.passed).toBe(false);
 expect(given.every(ports=>(ports as {run:{capacityWaitMs:number}}).run.capacityWaitMs===4500)).toBe(true);expect(given).toHaveLength(3);
 const only=await landTestFilesV1({overlay:directory,files:["ok.ts"]},{run,grantWait:{deadlineMilliseconds:4500}});
 expect(only.passed).toBe(true);expect(only.expired).toEqual([]);
}));

test("a landing whose test files did not run for lack of capacity is unverified with the reason capacity: it exits 3 and applies nothing, says so in both languages, and a real failure outranks it",scratch(async directory=>{
 const world=env(directory),expired=[{file:"lib/🧪️tests/🟦️.ts",holder:waiting}];
 const later=await landRunV1(world.root,request(world.stage),{...stub,tests:async()=>({passed:false,lines:[],failures:[],expired}),cacheDirectory:world.cache,now:inSlot},world.limits);
 const gate=later.gates.find(row=>row.id==="tests")!;
 expect(later.status).toBe("failed");expect(gate.status).toBe("unverified");expect(gate.reason).toBe("capacity");
 expect(gate.detail.join("\n")).toContain("NOT RUN (capacity)");expect(gate.detail.join("\n")).toContain("memory pressure");
 expect(landRetryLaterV1(later)).toBe(true);
 expect(result(later),JSON.stringify(result.errors?.[0])).toBe(true);expect(validateLandDocumentV1("Result",later)).toEqual([]);expect(landResultProblemsV1(later)).toEqual([]);
 expect(renderLandResultV1(later,"en")).toContain("tests: NOT RUN (capacity) after");
 expect(renderLandResultV1(later,"en")).toContain("retry later");expect(renderLandResultV1(later,"en")).not.toContain("tests: FAILED");expect(renderLandResultV1(later,"en")).not.toContain("host budget");
 expect(renderLandResultV1(later,"de")).toContain("tests: NICHT AUSGEFÜHRT (Kapazität) nach");
 const real=await landRunV1(world.root,request(world.stage),{...stub,tests:async()=>({passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["x"],detail:"d"}],expired}),cacheDirectory:world.cache,now:inSlot},world.limits);
 const hard=real.gates.find(row=>row.id==="tests")!;
 expect(hard.status).toBe("failed");expect(hard.reason).toBeUndefined();expect(landRetryLaterV1(real)).toBe(false);
}));
