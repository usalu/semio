import {expect,test} from "bun:test";
import {inspectSchedulerReceiptExecutablesV1,schedulerReceiptMissLineV1} from "../🟦️.ts";
test("missing and unreadable scheduler receipts refuse reuse",()=>{
 const result=inspectSchedulerReceiptExecutablesV1("/not-a-receipt", "a".repeat(64), "/not-a-manifest",()=>{throw Error("no source");});
 expect(result.value).toBeUndefined();expect(result.reason).toBeDefined();expect(schedulerReceiptMissLineV1(result.reason!)).toContain("scheduler");
});
