/** 🎯️ Law: a machine sets up the pinned tools its role needs and no others: the groups partition the tool table, a role selects the members of its groups in table order without the tools its platform does not provide, no role means every tool, an unknown role or a stray argument is refused in both languages, and the build backends follow the tools. */
import {expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {TOOL_SETUP_V1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {TOOL_ROLES_V1,TOOL_SCOPE_POLICY_V1,isToolRoleV1,parseToolsSetupAllV1,toolBackendsForRoleV1,toolIdsForRoleV1,toolIdsOutsideRoleV1,toolScopeSkippedLinesV1,toolsStageArgumentsV1} from "../🟦️.ts";

setDefaultTimeout(30000);
const python=testPythonV1(),here=import.meta.dir,table=TOOL_SETUP_V1;

test("the oracle in Python agrees with the table on the tools of every role and platform, on the tools left out and on every argument form",()=>{
 if(python===null)throw new Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({table:join(here,"../../🔣️.json"),policy:join(here,"../🧬️schema/🔣️.json"),roles:fixture.roles,outside:fixture.outside,arguments:fixture.arguments}),encoding:"utf8"});
 if(run.status!==0)throw new Error(run.stderr);
 const oracle=JSON.parse(run.stdout) as {roles:string[][];outside:string[][];arguments:(string|null)[];groupCount:Record<string,number>};
 expect(oracle.roles).toEqual(fixture.roles.map(row=>row.ids));
 expect(oracle.outside).toEqual(fixture.outside.map(row=>row.ids));
 fixture.roles.forEach(row=>expect(toolIdsForRoleV1(row.role,row.platform,table)).toEqual(row.ids));
 fixture.outside.forEach(row=>expect(toolIdsOutsideRoleV1(row.role,row.platform,table)).toEqual(row.ids));
 fixture.arguments.forEach((row,index)=>{
  if("refused" in row)expect(oracle.arguments[index]).toBe("refused");
  else expect(oracle.arguments[index]).toBe(row.role);
  if("refused" in row)expect(()=>parseToolsSetupAllV1(row.args)).toThrow(/Expected repo tools setup all \[worker\|server\].* \/ Erwartet wurde repo tools setup all \[worker\|server\]/su);
  else expect(parseToolsSetupAllV1(row.args)).toEqual(row.role===null?{}:{role:row.role});
 });
 expect(Object.values(oracle.groupCount).every(count=>count===1)).toBe(true);
});

test("the groups partition the tool table: every tool of the table is in exactly one group and every grouped tool is a tool of the table; every role names known groups",()=>{
 const grouped=Object.values(TOOL_SCOPE_POLICY_V1.groups).flat();
 expect([...grouped].sort()).toEqual([...table.groups.all].sort());expect(new Set(grouped).size).toBe(grouped.length);
 expect(table.tools.map(row=>row.id).sort()).toEqual([...table.groups.all].sort());
 for(const [role,groups] of Object.entries(TOOL_SCOPE_POLICY_V1.roles))for(const group of groups)expect(Object.keys(TOOL_SCOPE_POLICY_V1.groups),role).toContain(group);
 expect(TOOL_ROLES_V1).toEqual(["worker","server"]);expect(isToolRoleV1("worker")).toBe(true);expect(isToolRoleV1("builder")).toBe(false);expect(isToolRoleV1("toString")).toBe(false);
});

test("a role is a strict subset of the table on every platform and keeps the tools the ready stages need: the runtime group and the native toolchains",()=>{
 for(const platform of ["darwin","linux","win32"])for(const role of TOOL_ROLES_V1){
  const ids=toolIdsForRoleV1(role,platform,table);
  expect(ids.length).toBeLessThan(table.groups.all.length);
  for(const needed of ["bun","node","rustup","rust","go","uv","python","cmake","ninja"])expect(ids,`${role} ${platform}`).toContain(needed);
  if(role==="server"){expect(ids).not.toContain("dotnet");expect(ids).not.toContain("tectonic");}
  else{expect(ids).toContain("dotnet");expect(ids).toContain("tectonic");}
 }
});

test("the stage arguments carry the role and no role leaves them as declared",()=>{
 const declared=["tools","setup","all"];
 expect(toolsStageArgumentsV1(declared,undefined)).toEqual(declared);expect(toolsStageArgumentsV1(declared,"worker")).toEqual(["tools","setup","all","worker"]);
 expect(parseToolsSetupAllV1(toolsStageArgumentsV1(declared,"server"))).toEqual({role:"server"});
});

test("what a role leaves out is told in both languages and the backends of the left-out tools are not set up",()=>{
 expect(toolScopeSkippedLinesV1("server",["dotnet","tectonic"])).toEqual([
  "Role server: 2 pinned tool(s) of the table are not set up on this machine (dotnet, tectonic); install one on purpose with repo tools setup toolchains <tool>.",
  "Rolle server: 2 gepinnte(s) Werkzeug(e) der Tabelle werden auf diesem Rechner nicht eingerichtet (dotnet, tectonic); eines gezielt einrichten mit repo tools setup toolchains <Werkzeug>."
 ]);
 expect(toolScopeSkippedLinesV1("worker",[])).toEqual([]);
 expect(toolBackendsForRoleV1(["nx","bazel"],"worker","linux",table)).toEqual(["nx"]);
 expect(toolBackendsForRoleV1(["nx","bazel"],undefined,"linux",table)).toEqual(["nx","bazel"]);
});

test("an unknown role is refused in both languages by the selection too",()=>{
 expect(()=>toolIdsForRoleV1("builder","linux",table)).toThrow(/builder.* \/ .*builder/su);
});
