import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./growth-diagnostic.json" with {type:"json"};
import {formatRustImageGrowthDiagnosticV1} from "../../📥️opening/♻️reset/🧰️maintenance/🟦️.ts";

test("Rust image growth reports the bounded stage and cause",()=>{
 const db=new Database(":memory:");try{for(const row of rows){
  const actual=JSON.parse(formatRustImageGrowthDiagnosticV1(row.phase,row.reason,row.message===null?undefined:Error(row.message)));
  const oracle=db.query("SELECT replace(?1,char(10),' ') AS message").get(row.message) as {message:string|null};
  expect(actual.kind).toBe("repository-cache-grow-diagnostic");expect(actual.phase).toBe(row.phase);expect(actual.reason).toBe(row.reason);expect(actual.error??null).toBe(oracle.message);
 }const combined=JSON.parse(formatRustImageGrowthDiagnosticV1("resize","exception",new AggregateError([Error("resize refused"),Error("attach refused")],"grow failed")));expect(combined.error).toBe("grow failed | resize refused | attach refused");const value=JSON.parse(formatRustImageGrowthDiagnosticV1("resize","exception",Error("x".repeat(2000))));expect(value.error.length).toBeLessThanOrEqual(512);expect(value.error).not.toContain("\n");}finally{db.close();}
});
