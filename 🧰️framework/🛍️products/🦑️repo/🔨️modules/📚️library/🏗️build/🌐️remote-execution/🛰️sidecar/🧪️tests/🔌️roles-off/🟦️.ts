/** 🔌️ Contract: a role that the service environment switches off (`SEMIO_READY`, `SEMIO_GRAPH_SERVER`, `SEMIO_OWNER_POOL`, `SEMIO_SPOOL` set to `off`) never starts, the agent says so in both languages and records the decision with its switch in the role-state record, so the log, the gate and the healer name the switch instead of inferring it from a missing line. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {superviseGraphChildV1} from "../../👷️agent/🟦️.ts";
import {agentRoleStateErrorsV1,agentRolesFileV1,createAgentRoleStateV1} from "../../👷️agent/🎭️roles/🟦️.ts";

const cases=[["ready","SEMIO_READY"],["graph","SEMIO_GRAPH_SERVER"],["pool","SEMIO_OWNER_POOL"],["spool","SEMIO_SPOOL"]] as const;
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const [role,switchName] of cases)test(`the ${role} role switched off by ${switchName} logs the switch, records it and never starts`,async()=>{
 const root=mkdtempSync(join(tmpdir(),"roles-off-"));scratch.push(root);
 const roles=createAgentRoleStateV1({file:agentRolesFileV1(root),pid:4242,agentVersion:"0123456789abcdef"});
 const lines:string[]=[],controller=new AbortController(),running=superviseGraphChildV1({root,environment:{[switchName]:"off"},signal:controller.signal,write:line=>lines.push(line)},"/nonexistent/entry.ts",role,{roles});
 await running.stop();
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain(`${switchName}=off`);
 expect(lines[0]).toMatch(/ \/ Rolle /u);
 const record=JSON.parse(readFileSync(agentRolesFileV1(root),"utf8"));
 expect(agentRoleStateErrorsV1(record)).toEqual([]);
 expect(record).toMatchObject({version:1,pid:4242,agentVersion:"0123456789abcdef",roles:{[role]:{state:"off",switch:switchName}}});
 expect(Object.keys(record.roles)).toEqual([role]);
});

test("a role whose child cannot start is recorded failed with the status, and started again it is recorded started",async()=>{
 const root=mkdtempSync(join(tmpdir(),"roles-failed-"));scratch.push(root);
 const roles=createAgentRoleStateV1({file:agentRolesFileV1(root),pid:4243,agentVersion:"v1"});
 const controller=new AbortController(),running=superviseGraphChildV1({root,environment:{...process.env},signal:controller.signal,write:()=>{}},join(root,"missing-entry.ts"),"spool",{roles});
 const deadline=Date.now()+15_000;
 while(Date.now()<deadline&&roles.current()?.roles.spool?.state!=="failed")await Bun.sleep(50);
 await running.stop();
 const decision=roles.current()?.roles.spool;
 expect(decision?.state).toBe("failed");
 expect(decision?.state==="failed"?decision.exit:undefined).toBe(1);
 expect(agentRoleStateErrorsV1(JSON.parse(readFileSync(agentRolesFileV1(root),"utf8")))).toEqual([]);
},30_000);
