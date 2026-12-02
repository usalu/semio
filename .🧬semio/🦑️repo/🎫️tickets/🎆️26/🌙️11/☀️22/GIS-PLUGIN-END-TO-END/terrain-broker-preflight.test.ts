import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import fixture from "./terrain-broker-preflight.json" with {type:"json"};
const {requireTerrainBrokerOfferV1}=await import(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END/terrain-broker-preflight.mjs"));

test("terrain signed-space preflight matches independent broker admission",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select ?=200 and ?=1 accepted").get(row.status,row.offered===true?1:0) as {accepted:number};let accepted=true;try{await requireTerrainBrokerOfferV1(new Response(JSON.stringify({offered:row.offered}),{status:row.status,headers:{"content-type":"application/json"}}));}catch{accepted=false;}expect(accepted).toBe(row.accepted);expect(accepted).toBe(Boolean(oracle.accepted));}}finally{db.close();}
});
