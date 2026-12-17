import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{componentLaneMinimumV1}from"../🟦️.ts";
import rows from"./🔣️.json" with{type:"json"};

test("component lane runway covers the admitted forecast and driver reserve",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT nullif(max(coalesce(?1,0),CASE WHEN ?2>0 THEN ?2+?3 ELSE 0 END),0) AS value");
 for(const row of rows){expect(componentLaneMinimumV1(row.forecast,row.reserve,row.minimum??undefined)??null,row.name).toBe(row.expected);expect(oracle.get(row.minimum,row.forecast,row.reserve),row.name).toEqual({value:row.expected});}
});

