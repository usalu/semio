import { test, expect } from "bun:test";
import { runSessionAppSwitchV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { acceptDocumentEffects, createSinkAdmission } from "./sink-admission.ts";

test("switch blocks late admission while the admitted load drains", async () => {
 const gate=createSinkAdmission(), handle={}, events:string[]=[]; let release!:()=>void, pending=0;
 const load=new Promise<void>(resolve=>{release=resolve;});
 const accept=()=>acceptDocumentEffects({admitted:()=>gate.current(handle,1),tokens:[1],effect:()=>ok=>events.push("finish:"+ok),begin:()=>{pending++;return()=>{pending--;events.push("release")}},apply:async observe=>{await load;events.push("refresh");observe(true)},fault:()=>events.push("fault")});
 expect(accept()).toBe(true);
 const current={pluginId:"p",instanceId:1,app:{id:"old"},viewState:{}};
 const switchPromise=runSessionAppSwitchV1({session:current,resolveApp:()=>({id:"new"}),appId:app=>app.id,quiesce:async()=>{gate.close(handle,1);events.push("closed");while(pending) await new Promise(resolve=>setTimeout(resolve,1));return {settled:true,pending:0}},seal:()=>events.push("seal"),unseal:()=>gate.open(handle,1),createInstance:async()=>2,retire:async()=>{},defaultViewState:()=>({}),publish:()=>{},seedLayout:()=>{},refresh:async()=>{}},{pluginId:"p",appId:"new"});
 expect(accept()).toBe(false); expect(events).toEqual(["closed"]); release(); const outcome=await switchPromise;
 expect(outcome.status).toBe("switched");expect(events).toEqual(["closed","refresh","finish:true","release","seal"]);
});
