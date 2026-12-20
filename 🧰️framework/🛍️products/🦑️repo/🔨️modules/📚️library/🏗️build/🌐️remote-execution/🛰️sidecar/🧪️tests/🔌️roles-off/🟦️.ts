/** 🔌️ Contract: a role that the service environment switches off (`SEMIO_READY`, `SEMIO_GRAPH_SERVER`, `SEMIO_OWNER_POOL`, `SEMIO_SPOOL` set to `off`) never starts, and the agent says so in both languages, so the log (and the operator reading it through the mesh) names the switch instead of showing nothing. */
import {expect,test} from "bun:test";
import {superviseGraphChildV1} from "../../👷️agent/🟦️.ts";

const cases=[["ready","SEMIO_READY"],["graph","SEMIO_GRAPH_SERVER"],["pool","SEMIO_OWNER_POOL"],["spool","SEMIO_SPOOL"]] as const;

for(const [role,switchName] of cases)test(`the ${role} role switched off by ${switchName} logs the switch and never starts`,async()=>{
 const lines:string[]=[],controller=new AbortController(),running=superviseGraphChildV1({root:process.cwd(),environment:{[switchName]:"off"},signal:controller.signal,write:line=>lines.push(line)},"/nonexistent/entry.ts",role);
 await running.stop();
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain(`${switchName}=off`);
 expect(lines[0]).toMatch(/ \/ Rolle /u);
});
