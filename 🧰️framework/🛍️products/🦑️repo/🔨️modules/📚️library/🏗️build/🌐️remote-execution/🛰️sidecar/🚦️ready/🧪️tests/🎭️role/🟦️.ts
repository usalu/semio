/** 🎭️ Law: the stage `tools` of a fleet machine carries the role of the machine: a worker origin gets `worker`, the group server `server`, a machine outside a group nothing, every other stage stays as declared, and the readiness loop reads `repo tools setup all` with or without a known role as the tools stage that may run longer than its soft timeout while it makes standing progress. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1,readyStagesForRootV1,readyToolsRoleV1,readyToolsStageArgumentsV1,readyToolWarmEnvironmentV1} from "../../🟦️.ts";

test("a fleet origin is a worker, the group server is the server, a machine outside a group has no role",()=>{
 expect(readyToolsRoleV1("g1-m05","g1")).toBe("worker");
 expect(readyToolsRoleV1("g1-server","g1")).toBe("server");
 expect(readyToolsRoleV1("g2-server","g1")).toBe("worker");
 expect(readyToolsRoleV1("laptop",undefined)).toBeUndefined();
 expect(readyToolsRoleV1("laptop","")).toBeUndefined();
});

test("the tools stage takes the role as its last argument and no other stage changes; without a role the declared stages are returned as they are",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-role-"));
 try{
  expect(await readyStagesForRootV1(READY_STAGES_V1,root)).toBe(READY_STAGES_V1);
  for(const role of ["worker","server"]){
   const scoped=await readyStagesForRootV1(READY_STAGES_V1,root,role);
   expect(scoped.find(stage=>stage.name==="tools")!.arguments).toEqual(["tools","setup","all",role]);
   expect(scoped.filter(stage=>stage.name!=="tools")).toEqual(READY_STAGES_V1.filter(stage=>stage.name!=="tools"));
   expect(scoped.map(stage=>stage.name)).toEqual(READY_STAGES_V1.map(stage=>stage.name));
   expect(scoped.find(stage=>stage.name==="tools")!.inputs).toEqual(READY_STAGES_V1.find(stage=>stage.name==="tools")!.inputs);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the standing-progress grace of the tools stage applies to the tools setup with or without a known role and to nothing else",()=>{
 expect(readyToolsStageArgumentsV1(["tools","setup","all"])).toBe(true);
 expect(readyToolsStageArgumentsV1(["tools","setup","all","worker"])).toBe(true);
 expect(readyToolsStageArgumentsV1(["tools","setup","all","server"])).toBe(true);
 expect(readyToolsStageArgumentsV1(["tools","setup","all","builder"])).toBe(false);
 expect(readyToolsStageArgumentsV1(["tools","setup","toolchains","go"])).toBe(false);
 expect(readyToolsStageArgumentsV1(["dependencies","sync","--all"])).toBe(false);
});

test("only readiness tools setup receives required-only warm intent",()=>{
 const tools=READY_STAGES_V1.find(stage=>stage.name==="tools")!,key="SEMIO_TOOL_SETUP_WARM_SCOPE";
 for(const role of [undefined,"worker","server"]){const stage={...tools,arguments:role===undefined?tools.arguments:[...tools.arguments,role]},env=readyToolWarmEnvironmentV1(stage,{OTHER:"kept",[key]:"untrusted"});expect(env[key]).toBe("required");expect(env.OTHER).toBe("kept");}
 for(const stage of READY_STAGES_V1.filter(stage=>stage.name!=="tools"))expect(readyToolWarmEnvironmentV1(stage,{[key]:"required"})[key]).toBeUndefined();
 expect(readyToolWarmEnvironmentV1({...tools,arguments:["tools","setup","toolchains","go"]},{[key]:"required"})[key]).toBeUndefined();
});
