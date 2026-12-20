import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {inspectSchedulerReceiptExecutablesV1,schedulerReceiptMissLineV1} from "../../🟦️.ts";
test("missing scheduler receipt refuses reuse without probing source",()=>{const root=mkdtempSync(join(tmpdir(),"receipt-miss-"));try{let probes=0;const result=inspectSchedulerReceiptExecutablesV1(join(root,"absent"),"identity",join(root,"Cargo.toml"),()=>{probes++;return "x"});expect(result.value).toBeUndefined();expect(result.reason).toBeDefined();expect(schedulerReceiptMissLineV1(result.reason!)).toContain(result.reason!);expect(probes).toBe(0);}finally{rmSync(root,{recursive:true,force:true});}});
