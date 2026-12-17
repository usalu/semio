import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {privateOverlayCandidateV1,withPrivateOverlayClaimV1} from "../../🔌️real/🪟️private-overlay/🟦️.ts";

test("private overlay cleanup preserves live and newly claimed owners",async()=>{
 const db=new Database(":memory:");try{for(const row of cases){const events:string[]=[];const ports={owner:()=>row.active,claim:async()=>{events.push("claim");return row.claimed?()=>events.push("release"):undefined;}};const candidate=privateOverlayCandidateV1("/base",row.name,ports),oracle=db.query("SELECT NOT (?1 AND ?2) candidate").get(row.name.startsWith("o-")?1:0,row.active?1:0) as {candidate:number};expect(candidate).toBe(Boolean(oracle.candidate));expect(candidate).toBe(row.candidate);let removed=false;if(candidate)await withPrivateOverlayClaimV1("/base",row.name,ports,async()=>{events.push("remove");removed=true;});expect(removed).toBe(row.removed);if(row.claimed&&row.name.startsWith("o-")&&candidate)expect(events).toEqual(["claim","remove","release"]);}}finally{db.close();}
});
