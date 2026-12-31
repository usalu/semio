import {expect,test} from "bun:test";
import {documentTransferNoticeCodeV1,documentTransferNoticeTextV1} from "./🟦️.ts";

test("explains archive copy limits in both supported languages",()=>{
 for(const locale of ["en","de"]){
  const text=documentTransferNoticeTextV1("archive-copy-limit","model.semio",locale);
  expect(text).toContain("model.semio");expect(text.length).toBeGreaterThan(20);
 }
 expect(documentTransferNoticeCodeV1("archive-copy-limit")).toBe("shell.documentTransfer.archive-copy-limit");
});
