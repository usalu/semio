import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {cachedTestFileVitestLoadV1,testFileSelectionKeyV1} from "../🟦️.ts";

const selection={root:"p",include:["a/**"],exclude:[],environment:"dom" as const};
const scratch=async(body:(base:string,put:(file:string,text:string)=>void)=>Promise<void>)=>{
 const base=mkdtempSync(join(tmpdir(),"selection-cache-"));
 try{await body(base,(file,text)=>{mkdirSync(dirname(join(base,file)),{recursive:true});writeFileSync(join(base,file),text);});}finally{rmSync(base,{recursive:true,force:true});}
};

test("a config is loaded once while it and every file it imports stay unchanged, and again when the config or an import changes",()=>scratch(async(base,put)=>{
 put("p/cfg.ts","import {a} from \"./dep.ts\";import \"node:path\";export default a;");put("p/dep.ts","import {b} from \"./deep\";export const a=b;");put("p/deep.ts","export const b=1;");
 const calls:string[]=[],load=cachedTestFileVitestLoadV1(async(checkout,project,config)=>{calls.push(project+"|"+config);return selection;},{environment:{}});
 expect(await load(base,"p","cfg.ts")).toEqual(selection);expect(await load(base,"p","cfg.ts")).toEqual(selection);
 expect(calls).toEqual(["p|cfg.ts"]);
 put("p/deep.ts","export const b=2;");await load(base,"p","cfg.ts");
 expect(calls.length,"a changed transitive import voids the entry").toBe(2);
 put("p/cfg.ts","export default 1;");await load(base,"p","cfg.ts");
 expect(calls.length,"a changed config voids the entry").toBe(3);
 await load(base,"p","cfg.ts");
 expect(calls.length).toBe(3);
}));

test("a failed load is never stored, the test level is part of the key, and a closure beyond the cap is always loaded",()=>scratch(async(base,put)=>{
 put("p/cfg.ts","import \"./dep.ts\";");put("p/dep.ts","export {};");
 let fail=true,calls=0;const load=cachedTestFileVitestLoadV1(async()=>{calls++;if(fail)throw Error("boom");return selection;},{environment:{}});
 await expect(load(base,"p","cfg.ts")).rejects.toThrow("boom");fail=false;
 await load(base,"p","cfg.ts");await load(base,"p","cfg.ts");
 expect(calls).toBe(2);
 const key=(level:string|undefined)=>testFileSelectionKeyV1(base,join(base,"p/cfg.ts"),level===undefined?{}:{SEMIO_TEST_LEVEL:level});
 expect(key("long")).not.toBe(key("short"));expect(key("long")).toBe(key("long"));
 const capped=cachedTestFileVitestLoadV1(async()=>{calls++;return selection;},{environment:{},policy:{directory:[".cache","vitest-selection"],lockFile:"bun.lock",maximumFiles:1,version:1}});
 const before=calls;await capped(base,"p","cfg.ts");await capped(base,"p","cfg.ts");
 expect(calls-before).toBe(2);
 expect(readdirSync(join(base,".cache","vitest-selection")).every(name=>name.endsWith(".json"))).toBe(true);
}));
