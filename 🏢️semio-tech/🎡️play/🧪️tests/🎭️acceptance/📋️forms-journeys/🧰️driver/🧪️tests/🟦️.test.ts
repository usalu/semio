import {test, expect} from "bun:test";
import { EventEmitter } from "node:events";
import { Complaints } from "../🟦️.ts";
import { inputRefusalTextV1, inputRefusedV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import fixture from "./🔣️refusal.json";

function source(complaints: Complaints) {
 const page = new EventEmitter();
 complaints.watch(page as never,fixture.name);
 const refused = inputRefusedV1(fixture.inputSeq,"dispatch-failed",fixture.detail);
 if (refused.kind !== "refused") throw Error("expected refusal");
 const provenance={inputSeq:fixture.inputSeq,windowId:null,causedBy:null,origin:"user" as const};
 const line=(action:string)=>inputRefusalTextV1(action,refused,provenance);
 return {warn:(action:string)=>page.emit("console",{type:()=>"warning",text:()=>line(action)}),
  error:(action:string)=>page.emit("console",{type:()=>"error",text:()=>line(action)}),
  fault:()=>page.emit("pageerror",new Error("unrelated"))};
}

test("only one expected refusal is consumed and unrelated errors survive", async()=>{
 const complaints=new Complaints(), page=source(complaints);
 await complaints.expectInputRefusal(fixture.name,fixture.action,fixture.reason,async()=>{
  page.warn(fixture.action);page.warn(fixture.otherAction);page.error(fixture.action);page.fault();
 });
 expect(complaints.list).toHaveLength(3);
 expect(complaints.list.some(line=>line.includes(fixture.otherAction))).toBe(true);
 expect(complaints.list.some(line=>line.includes("pageerror"))).toBe(true);
 expect(complaints.list.some(line=>line.includes(fixture.action))).toBe(true);
});

test("a missing or repeated expected refusal fails",async()=>{
 const absent=new Complaints();
 await expect(absent.expectInputRefusal(fixture.name,fixture.action,fixture.reason,async()=>{})).rejects.toThrow();
 const duplicate=new Complaints(), page=source(duplicate);
 await expect(duplicate.expectInputRefusal(fixture.name,fixture.action,fixture.reason,async()=>{page.warn(fixture.action);page.warn(fixture.action)})).rejects.toThrow();
});
