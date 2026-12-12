import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createReadyStatusV1} from "../../🟦️.ts";
import{storeGateV1}from"../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

/** 🚨️ Contract: a status the schema refuses is never dropped in silence: ready.json carries the last valid record with a bilingual refusal `status-invalid`, and the log says it once per distinct fault. */
test("a status that fails its schema surfaces as a refusal on the last valid record and in the log",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-status-invalid-")),lines:string[]=[];let clock=1_000_000;
 try{
  await storeGateV1.settle(store);
  const status=createReadyStatusV1({store,origin:"g1-t1",now:()=>clock,report:line=>lines.push(line)}),file=join(store,"v1","origins","g1-t1","ready.json");
  status.update({state:"running",stage:"tools",tail:["good line"]});
  const first=JSON.parse(readFileSync(file,"utf8"));
  expect(first.refusal).toBeNull();
  clock+=6000;status.update({peakMegabytes:"broken" as never,tail:["lost line"]});
  const second=JSON.parse(readFileSync(file,"utf8"));
  expect(second.refusal.code).toBe("status-invalid");
  expect(second.refusal.en).toContain("last valid");expect(second.refusal.de).toContain("letzten gültigen");
  expect(second.tail,"the last valid record is kept, not the refused one").toEqual(["good line"]);
  expect(second.updatedMs).toBe(clock);
  expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");
  clock+=6000;status.update({stageIndex:1});
  expect(lines.length,"the same fault is said once").toBe(1);
 }finally{rmSync(store,{recursive:true,force:true});}
});
