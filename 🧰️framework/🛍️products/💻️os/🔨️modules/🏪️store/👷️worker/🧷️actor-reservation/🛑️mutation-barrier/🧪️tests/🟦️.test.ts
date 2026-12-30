import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import { ActorMutationBarrierV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";
for(const row of fixture.scenarios)test(row.name,async()=>{
 const barrier=new ActorMutationBarrierV1(8),parent=barrier.admit()!,child=parent.hold(),lease=barrier.pause()!;
 expect(barrier.admit()).toBeNull();parent.finish(true);
 if(row.steps.includes("finish-child"))child.finish(true);
 if(row.steps.includes("fail-child"))child.finish(false);
 const abort=new AbortController();if(!row.ready&&!row.steps.includes("fail-child"))abort.abort();
 expect(await lease.wait(abort.signal)).toBe(row.ready);lease.release();
});
test("held action can transfer ownership to nested terminal and effect while paused",async()=>{
 const barrier=new ActorMutationBarrierV1(8),parent=barrier.admit()!,lease=barrier.pause()!,terminal=parent.hold(),done=lease.wait(new AbortController().signal);let ready=false;void done.then(x=>{ready=x});parent.finish(true);await Promise.resolve();expect(ready).toBe(false);const effect=terminal.hold();terminal.finish(true);await Promise.resolve();expect(ready).toBe(false);effect.finish(true);expect(await done).toBe(true);lease.release();expect(barrier.admit()).not.toBeNull();
});
test("leases are exclusive and late release cannot retire a successor",async()=>{
 const barrier=new ActorMutationBarrierV1(4),a=barrier.pause()!;expect(barrier.pause()).toBeNull();a.release();const b=barrier.pause()!;a.release();expect(b.current()).toBe(true);expect(barrier.admit()).toBeNull();b.release();expect(barrier.admit()).not.toBeNull();
});
test("cancelled wait and actor close never grant readiness",async()=>{
 const barrier=new ActorMutationBarrierV1(4),work=barrier.admit()!,lease=barrier.pause()!,controller=new AbortController();const wait=lease.wait(controller.signal);controller.abort();expect(await wait).toBe(false);const again=lease.wait(new AbortController().signal);barrier.close();work.finish(true);expect(await again).toBe(false);expect(lease.current()).toBe(false);expect(barrier.admit()).toBeNull();
});
test("capacity refusal and failed child cannot produce a ready lease",async()=>{
 const barrier=new ActorMutationBarrierV1(1),work=barrier.admit()!;expect(barrier.admit()).toBeNull();expect(()=>work.hold()).toThrow("actor-mutation-barrier.capacity");work.finish(true);const lease=barrier.pause()!;expect(await lease.wait(new AbortController().signal)).toBe(false);
});

test("SQLite ledger independently agrees on the terminal and effect drain",async()=>{
 const db=new Database(":memory:");db.run("CREATE TABLE holds (id TEXT PRIMARY KEY)");const put=db.prepare("INSERT INTO holds VALUES (?)"),drop=db.prepare("DELETE FROM holds WHERE id = ?"),count=db.query("SELECT count(*) AS n FROM holds");
 const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!;put.run("action");const terminal=root.hold();put.run("terminal");const lease=barrier.pause()!;let outcome:boolean|undefined;const wait=lease.wait(new AbortController().signal).then(value=>{outcome=value});
 root.finish(true);drop.run("action");await Promise.resolve();expect((count.get() as {n:number}).n).toBe(1);expect(outcome).toBeUndefined();
 const effect=terminal.hold();put.run("effect");terminal.finish(true);drop.run("terminal");await Promise.resolve();expect((count.get() as {n:number}).n).toBe(1);expect(outcome).toBeUndefined();
 effect.finish(true);drop.run("effect");await wait;expect((count.get() as {n:number}).n).toBe(0);expect(outcome).toBe(true);db.close();lease.release();
});
