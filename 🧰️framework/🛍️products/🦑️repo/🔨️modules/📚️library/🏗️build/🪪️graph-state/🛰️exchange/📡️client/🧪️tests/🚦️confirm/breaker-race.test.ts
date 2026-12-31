import {test,expect} from "bun:test";
import {mkdtempSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {createGraphFleetClientV1} from "../../🟦️.ts";
import {GRAPH_STATE_POLICY_V1 as policy} from "../../../../🟦️.ts";
import fixture from "./breaker-race.json" with {type:"json"};

test("a concurrently opened breaker is not restamped by a late confirmation",async()=>{
 expect(new Ajv().validate({type:"object",required:["message","answer"],properties:{message:{type:"string"},answer:{const:"down"}},additionalProperties:false},fixture)).toBe(true);
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"),directory=mkdtempSync(join(base,"graph-breaker-"));let requests=0;
 try{const client=createGraphFleetClientV1({endpoint:"http://graph.invalid",instance:"test",token:undefined,upload:false,stateDirectory:directory},{fetch:async()=>{requests++;Bun.sleepSync(policy.timeouts.lookupMilliseconds+policy.breaker.lateMilliseconds+50);writeFileSync(join(directory,"down"),fixture.message);writeFileSync(join(directory,"probe"),JSON.stringify({pid:process.pid}));throw new DOMException("timeout","TimeoutError");}});
 expect(await client.getResult("0".repeat(64))).toBe(fixture.answer);expect(requests).toBe(1);expect(readFileSync(join(directory,"down"),"utf8")).toBe(fixture.message);
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);
