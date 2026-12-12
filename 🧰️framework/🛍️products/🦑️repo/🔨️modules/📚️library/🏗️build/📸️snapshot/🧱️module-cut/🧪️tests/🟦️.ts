import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {settleModuleCutV1,unresolvedImportsOfCutV1} from "../🟦️.ts";
import {moduleNewestChangeV1} from "../../../🏛️sealed/📤️promotion/🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"module-cut-")));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const receipt=(name:string)=>({liveRoot:join(base,name,"live"),snapshotRoot:join(base,name,"cut")});
const receiptModule=lib+"/🏭️generator-receipt/🟦️.ts",importer='import schema from "./🧬️schema/🔣️.json" with {type:"json"};\nexport const x=schema;\n';

test("an import the cut lacks is an unresolved row naming the file and the import; a present one is not",()=>{
  const r=receipt("a");
  put(r.snapshotRoot,receiptModule,importer);put(r.snapshotRoot,lib+"/other/🟦️.ts",'import {a} from "../🏭️generator-receipt/🟦️.ts";\nconst b=await import("./missing.ts");\n');
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([{path:receiptModule,reason:"unresolved",import:"./🧬️schema/🔣️.json"},{path:lib+"/other/🟦️.ts",reason:"unresolved",import:"./missing.ts"}]);
  put(r.snapshotRoot,lib+"/🏭️generator-receipt/🧬️schema/🔣️.json","{}");put(r.snapshotRoot,lib+"/other/missing.ts","");
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([]);
});

test("a torn cut is cut again until the missing file arrived, then sealed",async()=>{
  const r=receipt("b");let at=Date.now()+60000,calls=0;const lines:string[]=[];
  put(r.snapshotRoot,receiptModule,importer);put(r.liveRoot,receiptModule,importer);
  const sealed=await settleModuleCutV1({receipt:r,quietMilliseconds:0,now:()=>at,sleep:async()=>{at+=1000;},say:line=>lines.push(line),newestChange:(root,files)=>moduleNewestChangeV1(root,files),
    reacquire:async()=>{calls++;put(r.snapshotRoot,lib+"/🏭️generator-receipt/🧬️schema/🔣️.json","{}");return r;}});
  expect(sealed).toBe(r);expect(calls).toBe(1);
  expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");expect(lines[0]).toContain("🧬️schema/🔣️.json");
});

test("a cut whose modules keep moving is pinned as it is after the bound, with an en/de notice, never refused and never sent to the live tree",async()=>{
  const r=receipt("c");let at=Date.now();const lines:string[]=[];let calls=0;
  put(r.snapshotRoot,receiptModule,"export const x=1;\n");put(r.liveRoot,receiptModule,"export const x=1;\n");
  const sealed=await settleModuleCutV1({receipt:r,quietMilliseconds:3600000,now:()=>at,sleep:async()=>{at+=60000;},say:line=>lines.push(line),newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>{calls++;return r;}});
  expect(sealed).toBe(r);expect(calls).toBe(2);
  expect(lines.at(-1)).toContain("festgehalten");expect(lines.at(-1)).toContain("pinned");expect(lines.at(-1)).toContain("generator-receipt");
});

test("a cut still lacking an import after the bound is the typed en/de refusal naming the path",async()=>{
  const r=receipt("e");let at=Date.now()+60000;
  put(r.snapshotRoot,receiptModule,importer);put(r.liveRoot,receiptModule,importer);
  const error=await settleModuleCutV1({receipt:r,quietMilliseconds:0,now:()=>at,sleep:async()=>{at+=60000;},newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>r}).catch(value=>value);
  expect((error as {code:string}).code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");
  expect((error as Error).message).toContain("Quellstand");expect((error as Error).message).toContain("generator-receipt");
});

test("test folders of the modules are not part of the cut that must settle",()=>{
  const r=receipt("f");
  put(r.snapshotRoot,lib+"/x/🧪️tests/🟦️.ts",'import "./💽️missing.json";\n');put(r.snapshotRoot,lib+"/x/🟦️.ts","export const y=1;\n");
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([]);
});

test("imports named by template texts, comments and string literals of typed modules are not imports",()=>{
  const r=receipt("g");
  put(r.snapshotRoot,lib+"/y/🟦️.ts",'/** `import schema from "./x.json"` */\nexport const probe:string=`await import("./probe.mjs");`;\nexport const v:Record<string,number>={};\nconst typed=(a:number):number=>a;\nexport const q=typed(1)+(await import("./real.ts")).n;\n');
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([{path:lib+"/y/🟦️.ts",reason:"unresolved",import:"./real.ts"}]);
});

test("a settled cut is returned at once",async()=>{
  const r=receipt("d");put(r.snapshotRoot,receiptModule,"export const x=1;\n");put(r.liveRoot,receiptModule,"export const x=1;\n");
  expect(await settleModuleCutV1({receipt:r,quietMilliseconds:0,newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>{throw Error("never");}})).toBe(r);
});
