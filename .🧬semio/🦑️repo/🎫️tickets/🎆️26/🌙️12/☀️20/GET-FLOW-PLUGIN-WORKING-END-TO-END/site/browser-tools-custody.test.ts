import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { browserToolDeliveriesV1, runNativeBrowserToolPublicationV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-tools/🟦️.ts";

test("each selected delivery has one owned publication", () => {
 const rows=browserToolDeliveriesV1("/tmp/products","release");
 const db=new Database(":memory:");
 try {
  const oracle=db.query("select count(*) n, count(distinct json_extract(value, ?)) ids, count(distinct json_extract(value, ?)) paths from json_each(?)").get("$.id","$.request.path",JSON.stringify(rows)) as {n:number;ids:number;paths:number};
  expect(oracle.n).toBeGreaterThan(0);
  expect(oracle.ids).toBe(oracle.n);
  expect(oracle.paths).toBe(oracle.n);
  expect(rows.some(row=>row.id==="flow-browser")).toBe(true);
 } finally { db.close(); }
});

test("the producer proof reaches the exact collector scope", async () => {
 const proof=Object.freeze({token:"proof"}),rows=[{path:"/owned",owner:"engine"}],seen:unknown[]=[];
 const collector={produce:async (outputs:unknown,run:(report:(value:unknown)=>Promise<void>)=>Promise<void>)=>{seen.push(outputs);await run(async value=>{seen.push(value)})}};
 await runNativeBrowserToolPublicationV1(collector as never,rows,async publish=>{await publish({} as never,proof as never)});
 expect(seen).toEqual([rows,proof]);
 const refused={produce:async()=>{throw Error("custody refused")}};
 await expect(runNativeBrowserToolPublicationV1(refused as never,rows,async()=>{})).rejects.toThrow("custody refused");
});

test("site stage ordering retains the selected lane", async () => {
 const {runPinnedComponentStagesV1}=await import("../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🟦️.ts");
 const actual:string[]=[];
 const result=await runPinnedComponentStagesV1({signal:new AbortController().signal,describe:async()=>{actual.push("describe")},withLane:async use=>{actual.push("hold");const value=await use("lane");actual.push("release");return value},finish:async lane=>{actual.push(lane);return 7}});
 expect(result).toBe(7);expect(actual).toEqual(["describe","hold","lane","release"]);
});
