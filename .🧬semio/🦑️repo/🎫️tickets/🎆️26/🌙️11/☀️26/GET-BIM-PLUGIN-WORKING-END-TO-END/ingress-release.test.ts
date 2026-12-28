import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {commandIngressBusyV1,serializeCommandIngressForActor,subscribeCommandIngressReleaseV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";
import fixture from "./ingress-release.json" with {type:"json"};

test("release listeners observe a finished held ingress and can unsubscribe",async()=>{
 let started!:()=>void,finish!:()=>void,notifications=0;
 const ready=new Promise<void>(resolve=>{started=resolve}),hold=new Promise<void>(resolve=>{finish=resolve});
 const db=new Database(":memory:");
 const oracle=db.query("select count(*) as count from json_each(?1)").get(JSON.stringify([fixture.actor])) as {count:number};db.close();
 expect(oracle.count).toBe(fixture.notifications);
 const stop=subscribeCommandIngressReleaseV1(()=>notifications++);
 const run=serializeCommandIngressForActor(fixture.actor,async()=>{started();await hold});
 await ready;expect(commandIngressBusyV1(fixture.actor)).toBe(true);expect(commandIngressBusyV1(fixture.other)).toBe(false);
 finish();await run;expect(commandIngressBusyV1(fixture.actor)).toBe(false);expect(notifications).toBe(fixture.notifications);
 stop();await serializeCommandIngressForActor(fixture.actor,async()=>{});expect(notifications).toBe(fixture.notifications);
});
