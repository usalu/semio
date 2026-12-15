/** 🧊️ Contract: `cache cas volume` moves a plain legacy store aside without asking (never deleted) and puts the store on its elastic volume, `--compact` only gives freed bands back when the volume is idle, and a flag the verb does not know is refused. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casVolumeRunV1} from "../../🟦️.ts";
import {runCasCommandV1} from "../../../⌨️command/🟦️.ts";

const scratch:string[]=[],home=()=>{const made=mkdtempSync(join(tmpdir(),"cas-volume-command-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const ports={signal:new AbortController().signal,progress:async()=>undefined};

test.skipIf(process.platform!=="darwin")("a plain legacy store is moved aside and the store lives on an elastic volume, compacted only on request",async()=>{
 const base=home(),root=join(base,".cache","semio","cas"),lines:string[]=[],context={workspace:base,environment:{HOME:base},write:(line:string)=>lines.push(line)};
 mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","object"),"x");
 try{
  expect(await runCasCommandV1(["volume"],context,ports)).toBe(0);
  const aside=readdirSync(join(base,".cache","semio")).find(name=>name.startsWith("cas.legacy-"));
  expect(aside).toBeDefined();expect(existsSync(join(base,".cache","semio",aside!,"v1","object"))).toBe(true);
  expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);expect(existsSync(join(root+".sparsebundle","Info.plist"))).toBe(true);
  expect(lines.join("\n")).toContain(" / ");
  lines.length=0;
  expect(await runCasCommandV1(["volume","--compact"],context,ports)).toBe(0);
  expect(lines.join("\n")).toContain("gave back");
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],ports.signal).catch(()=>undefined);}
},120000);

test("a flag the verb does not know is refused",async()=>{
 const base=home();
 await expect(runCasCommandV1(["volume","--bogus"],{workspace:base,environment:{HOME:base},write:()=>undefined},ports)).rejects.toThrow("build.cas.usage-cache-cas-status-adopt-gc-volume");
});
