import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️deferred-settlement.json" with {type:"json"};
import schema from "./🧬️schema/🔣️deferred-settlement.json" with {type:"json"};
import {settleAcknowledgedPluginTurns,settlePluginTurn} from "./🟦️.ts";

const idle={uiPatches:[],effects:[],status:{tag:"idle"},nextWake:null};

test("settlement clears consumed actor debt while retaining real debt and required surfaces",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 const counts=db.query("select coalesce(?, 0) as stale, ? as pending").get(null,fixture.positive[1]) as {stale:number;pending:number};
 expect(counts).toEqual({stale:0,pending:1});db.close();
 let crossings=0;
 const activation={actorId:"deferred-stale",assertActive(){},turn:async()=>{crossings++;return idle}};
 await settlePluginTurn(activation.actorId,{...idle,deferredEvents:fixture.stale},"Interactive",new Set(),undefined,false,activation as never);
 expect(crossings).toBe(1);
 let positive=0;
 const pending={actorId:"deferred-positive",assertActive(){},turn:async()=>({...idle,deferredEvents:fixture.positive[++positive]??0})};
 await settlePluginTurn(pending.actorId,{...idle,deferredEvents:fixture.positive[0]},"Interactive",new Set(),undefined,false,pending as never);
 expect(positive).toBe(fixture.positive.length-1);
 let mandatory=0;
 const required={actorId:"deferred-required",assertActive(){},turn:async()=>++mandatory===1?{...idle,status:{tag:"more-work"}}:{...idle,uiPatches:[{surface:{instance:1,surface:"required"}}]}};
 await settlePluginTurn(required.actorId,{...idle,status:{tag:"more-work"},deferredEvents:fixture.stale},"Interactive",new Set([fixture.requiredSurface]),undefined,false,required as never);
 expect(mandatory).toBe(fixture.mandatoryCrossings);
 let absent=0;
 const missing={actorId:"deferred-missing",assertActive(){},turn:async()=>{absent++;return idle}};
 await expect(settlePluginTurn(missing.actorId,{...idle,deferredEvents:fixture.stale},"Interactive",new Set([fixture.requiredSurface]),undefined,false,missing as never)).rejects.toThrow("stopped without publishing requested UI surfaces");
 expect(absent).toBe(1);
});

test("the last acknowledged actor reply clears previously reported debt",async()=>{
 let crossings=0;
 const activation={actorId:"deferred-acked",assertActive(){},turn:async()=>{crossings++;return idle}};
 await settleAcknowledgedPluginTurns(activation.actorId,[{...idle,deferredEvents:fixture.stale},idle],[],undefined,activation as never);
 expect(crossings).toBe(0);
});

test("patch acknowledgement does not erase deferred surface requests", async () => {
 let crossings = 0;
 const patch = (surface: string) => ({surface:{instance:1,surface}});
 const activation = {actorId:"deferred-ui-receipt",assertActive(){},turn:async()=>{
  crossings++;
  return {...idle,status:{tag:crossings===1?"more-work":"idle"},deferredEvents:fixture.positive[crossings],uiPatches:[patch(crossings===1?"tree":"history")]};
 }};
 const initial = {...idle,status:{tag:"more-work"},deferredEvents:fixture.positive[0],uiPatches:[patch("table")]};
 const accepted = await settlePluginTurn(activation.actorId,initial,"Interactive",new Set(["1:table","1:tree","1:history"]),async()=>({acknowledgements:[],turns:[idle]}),false,activation as never);
 expect(crossings).toBe(2);
 expect(accepted.uiPatches.map(p=>p.surface.surface)).toEqual(["table","tree","history"]);
});
