import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./frontend-binding.json" with{type:"json"};

test("managed frontend and Cargo authority follow separate routes",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT ?2 AND ?3 AND (?1='script' OR (?1='build' AND ?4)) AS frontend, ?2 AND ?3 AND ?1='build' AND ?4 AS cargo");
 for(const row of rows){const result=oracle.get(row.kind,Number(row.supported),Number(row.runtime),Number(row.testFile)) as {frontend:number;cargo:number};expect(Boolean(result.frontend)).toBe(row.frontend);expect(Boolean(result.cargo)).toBe(row.cargoProvider);}
});
