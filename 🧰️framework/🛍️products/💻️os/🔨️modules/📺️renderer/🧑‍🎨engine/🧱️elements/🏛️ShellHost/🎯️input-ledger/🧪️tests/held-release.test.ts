import {expect,test} from "bun:test";
import {registerHeldReleaseSourceV1,runAfterReleaseV1} from "../🟦️.ts";

test("held releases wait only for their root and unregister independently",async()=>{
 const root={},other={},hold=Promise.withResolvers<void>(),events:string[]=[];
 let active=true;
 const remove=registerHeldReleaseSourceV1(root,()=>active?hold.promise:null);
 await runAfterReleaseV1(other,async()=>{events.push("other");});
 const done=runAfterReleaseV1(root,async()=>{events.push("root");});
 await Promise.resolve();expect(events).toEqual(["other"]);
 active=false;hold.resolve();await done;expect(events).toEqual(["other","root"]);
 const block=Promise.withResolvers<void>();
 const second=registerHeldReleaseSourceV1(root,()=>block.promise);remove();
 const pending=runAfterReleaseV1(root,async()=>{events.push("second");});
 await Promise.resolve();expect(events).toEqual(["other","root"]);
 second();block.resolve();await pending;expect(events).toEqual(["other","root","second"]);
});

test("retirement releases an existing waiter and rejected releases refuse its action",async()=>{
 const root={},hold=Promise.withResolvers<void>();let invoked=0;
 const remove=registerHeldReleaseSourceV1(root,()=>hold.promise);
 const pending=runAfterReleaseV1(root,async()=>{invoked++;});
 remove();hold.resolve();await pending;expect(invoked).toBe(1);
 const failure=Promise.withResolvers<void>(),drop=registerHeldReleaseSourceV1(root,()=>failure.promise);
 const refused=runAfterReleaseV1(root,async()=>{invoked++;});
 failure.reject(new Error("stroke failed"));
 await expect(refused).rejects.toThrow("stroke failed");expect(invoked).toBe(1);drop();
});
