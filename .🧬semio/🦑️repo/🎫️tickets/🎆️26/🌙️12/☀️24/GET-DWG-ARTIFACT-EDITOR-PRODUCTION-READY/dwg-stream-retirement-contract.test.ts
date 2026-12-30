import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-stream-retirement-contract.json" with {type:"json"};
const db=new Database(":memory:");
const q=db.query(`SELECT CASE
 WHEN NOT ?1 THEN 'refused'
 WHEN ?2 THEN 'already-published'
 WHEN ?3='strict' AND ?4!='incremental' THEN 'refused'
 WHEN ?3='existing-unproven' THEN 'existing-unproven'
 WHEN ?5 AND (NOT ?6 OR NOT ?7 OR NOT ?8) THEN 'closing'
 WHEN ?5 THEN 'cancelled'
 WHEN NOT ?9 THEN 'decoding'
 WHEN NOT ?6 OR NOT ?7 THEN 'closing'
 ELSE 'complete' END AS state`);
function actual(c:any){
 if(!c.owner)return "refused";
 if(c.published)return "already-published";
 if(c.mode==="strict"&&c.capability!=="incremental")return "refused";
 if(c.mode==="existing-unproven")return "existing-unproven";
 if(c.cancel)return c.streamEmpty&&c.sourceEmpty&&c.pendingEmpty?"cancelled":"closing";
 if(!c.done)return "decoding";
 return c.streamEmpty&&c.sourceEmpty?"complete":"closing";
}
test("no terminal receipt before actual owned stream and source cleanup",()=>{
 for(const c of fixture.cases){
  expect(actual(c)).toBe(c.expected);
  const a=[c.owner,c.published,c.mode,c.capability,c.cancel,c.streamEmpty,c.sourceEmpty,c.pendingEmpty,c.done].map(v=>typeof v==="boolean"?Number(v):v);
  expect((q.get(...a) as any).state).toBe(c.expected);
 }
 db.close();
});
