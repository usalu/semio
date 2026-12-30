import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { SupersedeTransactionV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/transaction.ts";
import fixture from "./supersede-transaction.json";

for (const row of fixture.cases) test(row.id, async () => {
 const events:string[]=[], controller=new AbortController();let current=true;
 const tx=new SupersedeTransactionV1();
 const action=tx.run({signal:controller.signal, acquire:async()=>{events.push("acquire");return {owner:row.id==="null-owner"?null:fixture.owner,current:()=>current,release:()=>{events.push("release")}}}, approve:async()=>{events.push("approve");if(row.id==="stale")current=false;if(row.id==="aborted")controller.abort();return row.id!=="refused"}, replace:async lease=>{events.push("replace");expect(lease.owner).toBe(row.id==="null-owner"?null:fixture.owner);if(row.id==="throw")throw Error("replace failed");return 42}});
 if(row.id==="throw")await expect(action).rejects.toThrow("replace failed");else {const result=await action;expect(result.kind).toBe(row.id==="approved"||row.id==="null-owner"?"completed":row.id==="aborted"?"aborted":"refused");}
 const db=new Database(":memory:");db.run("CREATE TABLE events (position INTEGER PRIMARY KEY, name TEXT NOT NULL)");const put=db.prepare("INSERT INTO events VALUES (?, ?)");events.forEach((v,i)=>put.run(i,v));const names=db.query("SELECT name FROM events ORDER BY position").all().map((r:any)=>r.name);expect(names).toEqual(row.events);db.close();
});

test("concurrent requests are refused until replacement and release settle",async()=>{
 const tx=new SupersedeTransactionV1(),ready=Promise.withResolvers<void>(),end=Promise.withResolvers<void>();let acquired=0,released=0;
 const options={signal:new AbortController().signal,acquire:async()=>{acquired++;return {owner:fixture.owner,current:()=>true,release:()=>{released++}}},approve:async()=>true,replace:async()=>{ready.resolve();await end.promise;return 7}};
 const first=tx.run(options);await ready.promise;expect((await tx.run(options)).kind).toBe("busy");expect(acquired).toBe(1);end.resolve();expect((await first).kind).toBe("completed");expect(released).toBe(1);
});

test("abort during acquisition releases the acquired lease without approval",async()=>{
 const tx=new SupersedeTransactionV1(),ready=Promise.withResolvers<void>(),end=Promise.withResolvers<void>(),controller=new AbortController();let released=0,approved=0;
 const work=tx.run({signal:controller.signal,acquire:async()=>{ready.resolve();await end.promise;return {owner:fixture.owner,current:()=>true,release:()=>{released++}}},approve:async()=>{approved++;return true},replace:async()=>0});
 await ready.promise;controller.abort();end.resolve();expect((await work).kind).toBe("aborted");expect(released).toBe(1);expect(approved).toBe(0);
});

test("admission remains occupied while asynchronous release is pending",async()=>{
 const tx=new SupersedeTransactionV1(),ready=Promise.withResolvers<void>(),end=Promise.withResolvers<void>();
 const options={signal:new AbortController().signal,acquire:async()=>({owner:fixture.owner,current:()=>true,release:async()=>{ready.resolve();await end.promise}}),approve:async()=>true,replace:async()=>0};
 const first=tx.run(options);await ready.promise;expect((await tx.run(options)).kind).toBe("busy");end.resolve();expect((await first).kind).toBe("completed");
});
