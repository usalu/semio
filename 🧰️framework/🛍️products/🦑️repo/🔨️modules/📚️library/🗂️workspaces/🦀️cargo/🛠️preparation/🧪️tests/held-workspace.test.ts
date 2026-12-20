import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{cargoPreparationUsesClosureV1}from"../🟦️.ts";
import cases from"./held-workspace.json" with{type:"json"};

test("held workspace preparation never substitutes a partial closure",()=>{
 using db=new Database(":memory:");
 for(const row of cases){const oracle=Boolean((db.query("select not ?1 and not ?2 as closure").get(Number(row.retained),Number(row.held)) as {closure:number}).closure);expect(cargoPreparationUsesClosureV1(row.retained,row.held)).toBe(row.closure);expect(oracle).toBe(row.closure);}
});
