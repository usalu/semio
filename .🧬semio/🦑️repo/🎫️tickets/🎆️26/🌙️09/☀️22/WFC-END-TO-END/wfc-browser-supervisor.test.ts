import {expect,test} from "bun:test";
import {plan,runVariant,type Runtime} from "./wfc-browser-supervisor.ts";

test("five independent ports have both managed serve and activated scenario commands",()=>{
 expect(plan.map(row=>[row.variant,row.port])).toEqual([["bitmap",6041],["grid2d",6042],["wfc2d",6043],["grid3d",6044],["wfc3d",6045]]);
 for(const row of plan){expect(row.serve).toEqual(["dev","playground",row.variant,"react","prototype"]);expect(row.scenario).toContain("--activated");expect(row.scenario).toContain(row.url);}
});

test("only a newly spawned live serve runs a scenario and is stopped on success or failure",async()=>{
 for(const status of [0,1]){
  const events:string[]=[];let probes=0;
  const world:Runtime={free:async()=>{events.push("free");return true;},launch:async()=>{events.push("launch");return{alive:()=>true,stop:async()=>{events.push("stop");}};},probe:async()=>{events.push("probe");return ++probes===2;},pause:async()=>{events.push("pause");},scenario:async()=>{events.push("scenario");return status;},cancelled:()=>false};
  expect(await runVariant(plan[0]!,world)).toBe(status);expect(events).toEqual(["free","launch","probe","pause","probe","scenario","stop"]);
 }
});

test("an occupied port is refused and an early child exit still cleans up its own child",async()=>{
 let launches=0,stops=0;const world:Runtime={free:async()=>false,launch:async()=>{launches++;return{alive:()=>false,stop:async()=>{stops++;}};},probe:async()=>true,pause:async()=>{},scenario:async()=>0,cancelled:()=>false};
 await expect(runVariant(plan[0]!,world)).rejects.toThrow("occupied");expect(launches).toBe(0);
 world.free=async()=>true;await expect(runVariant(plan[0]!,world)).rejects.toThrow("exited before readiness");expect(stops).toBe(1);
});
