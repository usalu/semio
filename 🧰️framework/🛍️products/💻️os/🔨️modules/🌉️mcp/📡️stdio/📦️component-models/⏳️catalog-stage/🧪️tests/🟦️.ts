import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import cases from"./🔣️.json";
import{createMcpCatalogStageGateV1}from"../🟦️.ts";

test.each(cases)("catalog stage gates a model: $name",async row=>{
 using db=new Database(":memory:");expect(Boolean((db.query("select ?1=0 as accepted").get(row.status) as {accepted:number}).accepted)).toBe(row.accepted);
 const gate=createMcpCatalogStageGateV1(),controller=new AbortController();let finished=false;const waiting=gate.wait(controller.signal).then(()=>{finished=true;return true;},()=>{finished=true;return false;});await Promise.resolve();expect(finished).toBe(false);gate.settle(row.status);expect(await waiting).toBe(row.accepted);
});
test("cancelled model wait does not wait for catalog staging",async()=>{const gate=createMcpCatalogStageGateV1(),controller=new AbortController(),waiting=gate.wait(controller.signal);controller.abort(Error("cancelled"));await expect(waiting).rejects.toThrow("cancelled");});
