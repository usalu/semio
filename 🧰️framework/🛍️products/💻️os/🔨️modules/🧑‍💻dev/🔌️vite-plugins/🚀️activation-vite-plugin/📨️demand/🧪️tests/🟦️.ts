import {expect,test} from "bun:test";
import {withComponentDemandTransportV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🟦️.ts";
import {requestCutComponentV1,materializeCutClosureV1,requireCutDemandV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("cut closure demands every declared ID before checking and publishing installed bytes",async()=>{
 const events:string[]=[];
 await withComponentDemandTransportV1(fixture.closure,async id=>{events.push("demand:"+id);},async channel=>{
  await materializeCutClosureV1(fixture.closure,id=>requestCutComponentV1(channel,id,new AbortController().signal),id=>{events.push("prepared:"+id);return true;},async id=>{events.push("served:"+id);return fixture.served.includes(id);},async id=>{events.push("publish:"+id);});
 });
 expect(events).toEqual(fixture.events);
});

test("cut demand rejects missing authority, unknown IDs, failed publication and aborted callers",async()=>{
 expect(()=>requireCutDemandV1(undefined)).toThrow();
 await withComponentDemandTransportV1(["gis"],async()=>{},async channel=>{
  await expect(requestCutComponentV1(channel,"missing",new AbortController().signal)).rejects.toThrow();
  const stop=new AbortController();stop.abort();await expect(requestCutComponentV1(channel,"gis",stop.signal)).rejects.toThrow();
 });
 const events:string[]=[];await expect(materializeCutClosureV1(["gis"],async()=>{},()=>false,async()=>true,async()=>{events.push("publish");})).rejects.toThrow();expect(events).toEqual([]);
});
