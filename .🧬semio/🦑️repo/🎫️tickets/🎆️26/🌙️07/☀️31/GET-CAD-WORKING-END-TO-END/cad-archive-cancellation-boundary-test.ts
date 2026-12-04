/** 🧪️ Exercises the actual serialized actor ingress with the real archive cancel decoder. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {encodeAppCommand} from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import {inspectEncodedAppCommand} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import {drainIngressBoundaryRunsV1,runBesideCommandIngressV1,serializeCommandIngressForActor} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";

test("the ordinary archive cancel waits behind an owned actor ingress",async()=>{
 const actor="archive-cancel-boundary-law",events:string[]=[],db=new Database(":memory:");let release!:()=>void,entered!:()=>void;const held=new Promise<void>(resolve=>release=resolve),active=new Promise<void>(resolve=>entered=resolve);
 const owner=serializeCommandIngressForActor(actor,async()=>{events.push("owner-enter");entered();await held;events.push("owner-exit");});
 try{await active;const command=encodeAppCommand({CancelDocumentArchiveLoad:{seq:44,operation:17}}),inspection=inspectEncodedAppCommand([command]);expect(inspection).toMatchObject({operation:"CancelDocumentArchiveLoad",actionId:null,lane:"Interactive"});const cancel=serializeCommandIngressForActor(actor,async()=>{events.push("archive-cancel");});await Bun.sleep(10);expect(events).toEqual(["owner-enter"]);release();await Promise.all([owner,cancel]);expect(events).toEqual(["owner-enter","owner-exit","archive-cancel"]);db.exec("create table chronology(position integer, event text)");for(const [i,event] of events.entries())db.query("insert into chronology values(?,?)").run(i,event);expect((db.query("select (select position from chronology where event='owner-exit') < (select position from chronology where event='archive-cancel') as ordered").get() as {ordered:number}).ordered).toBe(1);}finally{release();await owner.catch(()=>{});db.close();}
},10000);


test("the beside boundary carries actor identity but no archive operation authority",async()=>{
 const actor="archive-cancel-beside-law",events:string[]=[];let entered!:()=>void,advance!:()=>void;const active=new Promise<void>(resolve=>entered=resolve),boundary=new Promise<void>(resolve=>advance=resolve);
 const owner=serializeCommandIngressForActor(actor,async()=>{entered();await boundary;await drainIngressBoundaryRunsV1(actor);events.push("owner-exit");});
 try{await active;const beside=runBesideCommandIngressV1(actor,async()=>{events.push("beside");return 17;});expect(beside).not.toBeNull();await Bun.sleep(10);expect(events).toEqual([]);advance();expect(await beside).toBe(17);await owner;expect(events).toEqual(["beside","owner-exit"]);expect(runBesideCommandIngressV1("different-actor",async()=>17)).toBeNull();}finally{advance();await owner.catch(()=>{});}
},10000);
