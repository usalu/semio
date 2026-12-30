import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createToolRegistersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { passiveCameraLoadCancellationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts";

test("tool generations are isolated by live application and retired independently",()=>{
 const registers=createToolRegistersV1(),a=registers.forApp("a"),b=registers.forApp("b");
 expect(a.read().value).toBeNull(); expect(b.read().value).toBeNull();
 expect(a.write("select",0).kind).toBe("applied"); expect(b.read().value).toBeNull();
 expect(registers.forApp("a")).toBe(a); registers.retain(new Set(["b"]));
 expect(registers.forApp("a").read().value).toBeNull(); expect(registers.forApp("b")).toBe(b);
});

test("only the exact passive camera cancellation of a current load is contained",()=>{
 const db=new Database(":memory:");
 try {for(const [origin,verb,kind,fault,current] of [["tick","setCamera","view","interactive-job.cancelled",1],["user","setCamera","view","interactive-job.cancelled",1],["tick","setCamera","view","interactive-job.cancelled",0],["tick","other","view","interactive-job.cancelled",1],["tick","setCamera","edit","interactive-job.cancelled",1],["tick","setCamera","view","other",1]] as const){
  const oracle=db.query("select ?1=?2 and ?3=?4 and ?5=?6 and ?7=?8 and ?9=1 as allowed").get(origin,"tick",verb,"setCamera",kind,"view",fault,"interactive-job.cancelled",current) as {allowed:number};
  expect(passiveCameraLoadCancellationV1(origin,verb,kind,fault,()=>Boolean(current))).toBe(Boolean(oracle.allowed));
 }} finally {db.close();}
});
