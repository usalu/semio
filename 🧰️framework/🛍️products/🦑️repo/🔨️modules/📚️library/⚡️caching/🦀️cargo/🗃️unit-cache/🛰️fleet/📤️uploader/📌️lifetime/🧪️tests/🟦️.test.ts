import {expect,test} from "bun:test";
import {planSpoolPinSnapshotV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
test("unknown and partial observations retain prior pins",()=>{for(const row of rows)expect(planSpoolPinSnapshotV1(row.before,row.observation as never)).toEqual({digests:row.after,release:row.release});});

test("refresh preserves pending pins through a pause and only a complete empty scan releases",async()=>{
 const {createSpoolPinLifetimeV1}=await import("../🟦️.ts"),calls:string[]=[],a="a".repeat(64),b="b".repeat(64);
 const life=createSpoolPinLifetimeV1({root:"unused",holder:"test",refreshMilliseconds:60000,ports:{pin:async digests=>{calls.push(digests.join(","));},release:async()=>{calls.push("release");}}});
 try{await life.observe({state:"complete",digests:[a]});await life.observe({state:"unknown",digests:[]});await life.observe({state:"partial",digests:[b]});await life.refresh();expect(calls).toEqual([a,a,a+","+b,a+","+b]);await life.observe({state:"complete",digests:[]});expect(calls.at(-1)).toBe("release");}finally{await life.close();}
});

test("real CAS retains pending pin and releases only after a complete empty scan",async()=>{
 const {mkdtempSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),{readCasPinsV1}=await import("../../../../../../../🏗️build/🗄️cas/📌️pins/🟦️.ts"),{createSpoolPinLifetimeV1}=await import("../🟦️.ts");
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"pins-")),digest="c".repeat(64),life=createSpoolPinLifetimeV1({root,holder:"test-spool",refreshMilliseconds:60000});
 try{await life.observe({state:"complete",digests:[digest]});expect((await readCasPinsV1(root,Date.now())).has(digest)).toBe(true);await life.observe({state:"unknown",digests:[]});await life.refresh();expect((await readCasPinsV1(root,Date.now())).has(digest)).toBe(true);await life.observe({state:"complete",digests:[]});expect((await readCasPinsV1(root,Date.now())).has(digest)).toBe(false);}finally{await life.close();rmSync(root,{recursive:true,force:true});}
});

test("a failed replacement retains the previous in-memory snapshot",async()=>{
 const {createSpoolPinLifetimeV1}=await import("../🟦️.ts"),a="a".repeat(64),b="b".repeat(64),writes:string[]=[];let fail=false;
 const life=createSpoolPinLifetimeV1({root:"unused",holder:"test",refreshMilliseconds:60000,ports:{pin:async d=>{if(fail)throw Error("unavailable");writes.push(d.join(","));},release:async()=>{}}});
 try{await life.observe({state:"complete",digests:[a]});fail=true;await expect(life.observe({state:"complete",digests:[b]})).rejects.toThrow();fail=false;await life.refresh();expect(writes).toEqual([a,a]);await expect(life.close()).rejects.toThrow();await life.observe({state:"complete",digests:[]});}finally{await life.close();}
});

test("closing waits for an in-flight pin and refuses concurrent snapshots",async()=>{
 const {createSpoolPinLifetimeV1}=await import("../🟦️.ts"),a="a".repeat(64);let unblock!:()=>void;const blocked=new Promise<void>(done=>{unblock=done;});
 const life=createSpoolPinLifetimeV1({root:"unused",holder:"test",refreshMilliseconds:60000,ports:{pin:async()=>blocked,release:async()=>{}}});
 const update=life.observe({state:"complete",digests:[a]}),closing=life.close();await expect(life.observe({state:"complete",digests:[]})).rejects.toThrow();unblock();await update;await expect(closing).rejects.toThrow();await life.observe({state:"complete",digests:[]});await life.close();
});

test("a complete snapshot is pinned to the live successor before handoff",async()=>{
 const {mkdtempSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),{processIdentityForPidV1}=await import("../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"),{publishSpoolPinHandoffV1}=await import("../🟦️.ts");
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"handoff-")),child=Bun.spawn(["python3","-c","import time; time.sleep(2)"],{stdin:"ignore",stdout:"ignore",stderr:"ignore"}),digest="d".repeat(64);
 try{const identity=processIdentityForPidV1(child.pid),input={root,previousHolder:"old-spool",successorHolder:"new-spool",successor:identity,observation:{state:"complete" as const,digests:[digest]}};expect(await publishSpoolPinHandoffV1(input)).toBe(false);const {pinCasV1}=await import("../../../../../../../🏗️build/🗄️cas/📌️pins/🟦️.ts"),{CAS_POLICY_V1}=await import("../../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts");await pinCasV1(root,CAS_POLICY_V1,"old-spool",[digest],CAS_POLICY_V1.leaseMaxMs,Date.now());const result=await publishSpoolPinHandoffV1(input);expect(result).toBe(true);expect(await publishSpoolPinHandoffV1({root,previousHolder:"new-spool",successorHolder:"new-spool",successor:identity,observation:{state:"complete",digests:[digest]}})).toBe(false);}finally{await child.exited;rmSync(root,{recursive:true,force:true});}
});

test("handoff admission follows neutral vectors",async()=>{const {spoolPinHandoffAdmissibleV1}=await import("../🟦️.ts"),rows=(await import("./handoff.json",{with:{type:"json"}})).default;for(const row of rows)expect(spoolPinHandoffAdmissibleV1(row.previous,row.successor,{state:row.state as never,digests:row.digests})).toBe(row.expected);});
