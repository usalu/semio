/** 🧯️ A swap or restart needs the worktree entry to import: a failing import is a bilingual refusal. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {dryImportRefusalV1,supervisorEntryOfV1,swapRefusedMessageV1} from "../🟦️.ts";

test("an entry whose imports resolve passes, a lost export, a syntax error and a missing file refuse with the first line of the reason",async()=>{
 const base=mkdtempSync(join(tmpdir(),"dry-import-"));
 try{
  writeFileSync(join(base,"lib.ts"),"export const present=1;\n");
  writeFileSync(join(base,"good.ts"),'import {present} from "./lib.ts";\nexport const x=present;\n');
  writeFileSync(join(base,"lost-export.ts"),'import {gone} from "./lib.ts";\nexport const x=gone;\n');
  writeFileSync(join(base,"syntax.ts"),"export const = ;\n");
  expect(await dryImportRefusalV1(join(base,"good.ts"))).toBeUndefined();
  for(const name of ["lost-export.ts","syntax.ts","absent.ts"])expect((await dryImportRefusalV1(join(base,name)))?.length,name).toBeGreaterThan(0);
  writeFileSync(join(base,"hang.ts"),"await new Promise(done=>setTimeout(done,60000));\n");
  expect(await dryImportRefusalV1(join(base,"hang.ts"),{timeoutMilliseconds:300})).toContain("did not finish");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the finding names both languages and the entry lies where the boot stage runs it",()=>{
 const message=swapRefusedMessageV1("missing export");
 expect(message).toContain("swap is refused");expect(message).toContain("Wechsel wird verweigert");
 expect(supervisorEntryOfV1("/w")).toBe(join("/w","🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🔁️replica","🛟️supervisor","🟦️.ts"));
});
