import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{hostSampleFreshV1}from"../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};

test("sample admission follows the shared bounded freshness window",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT ?1>=0 AND ?2>=?1 AND ?2-?1<=?3 AS fresh");
 for(const row of fixture.cases){expect(hostSampleFreshV1(row.sample,row.now)).toBe(row.fresh);expect(Boolean((oracle.get(row.sample,row.now,schema.definitions.Protocol.const.staleSampleMilliseconds) as {fresh:number}).fresh)).toBe(row.fresh);}
});
