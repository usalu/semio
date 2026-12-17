import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{skipHostStartRefreshV1}from"../🟦️.ts";
import cases from"./host-start-refresh.json" with{type:"json"};

test("only the exact service host start skips optional refresh",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT json_group_array(value) = json_array('service','host','start') AS value FROM json_each(?1) WHERE NOT (key=0 AND value='repo') AND value NOT LIKE '--tool=%'");
 for(const row of cases){expect(skipHostStartRefreshV1(row.argv,{})).toBe(row.skip);expect(Boolean((oracle.get(JSON.stringify(row.argv)) as {value:number}).value)).toBe(row.skip);}
});
