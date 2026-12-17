import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{backgroundRefreshCommandV1}from"../🌡️background/🟦️.ts";
import cases from"./host-start-refresh.json" with{type:"json"};

test("only status commands can reach optional refresh",()=>{
 using db=new Database(":memory:");
 const oracle=db.query(`WITH command(args, start) AS (SELECT ?1, CASE ?1 ->> 0 WHEN 'repo' THEN 1 ELSE 0 END)
  SELECT NOT (args ->> start IN ('capacity','fleet','leases') AND args ->> (start+1)='status') AS skipped FROM command`);
 for(const row of cases){expect(!backgroundRefreshCommandV1(row.argv)).toBe(row.skip);expect(Boolean((oracle.get(JSON.stringify(row.argv)) as {skipped:number}).skipped)).toBe(row.skip);}
});
