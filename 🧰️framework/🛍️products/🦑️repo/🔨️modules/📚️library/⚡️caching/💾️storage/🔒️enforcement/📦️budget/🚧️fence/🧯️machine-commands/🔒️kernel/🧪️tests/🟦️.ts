/** 🧪️ Laws of the kernel guard: an invented `launchctl` is reached in no way, from a script file neither, ordinary programs start, the named tests are left alone, and a guard that fails says so. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {commandLineV1,confineProcessV1,guardServicesByKernelV1,kernelGuardsV1,kernelProfileV1} from "../🟦️.ts";

test.skipIf(process.platform!=="darwin")("no way of starting reaches the service manager from a confined process, and the same script reaches it from a free one",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"kernel-guard-"))),tool=join(root,"launchctl"),script=join(root,"script.sh"),log=join(root,"calls");
 try{
  writeFileSync(tool,`#!/bin/sh\necho called >> '${log}'\n`);writeFileSync(script,`#!/bin/sh\n'${tool}' bootstrap gui/501 x.plist\n`);for(const file of [tool,script])chmodSync(file,0o755);
  const run=spawnSync(process.execPath,[join(import.meta.dir,"🔬️confined.ts"),tool,script],{encoding:"utf8"}),answer=JSON.parse(run.stdout);
  expect(answer.reason,run.stderr).toBeNull();
  for(const [way,code] of Object.entries(answer.rows))expect(code,way).not.toBe(0);
  expect([existsSync(log),answer.ps,answer.plain]).toEqual([false,0,0]);
  expect([spawnSync(script).status,existsSync(log)]).toEqual([0,true]);
  const oracle=spawnSync("/usr/bin/sandbox-exec",["-p",kernelProfileV1([tool]),script],{encoding:"utf8"});
  if(!oracle.stderr.includes("sandbox_apply"))expect(oracle.status).toBe(126);
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test.skipIf(process.platform==="win32")("the command line names every test file, not only the first",()=>{
 const root=mkdtempSync(join(tmpdir(),"kernel-line-")),files=["🧪️a.test.ts","🧪️b.test.ts"].map(name=>join(root,name));
 try{
  for(const file of files)writeFileSync(file,`import {test} from 'bun:test';test('x',()=>{});`);
  const preload=join(root,"preload.ts");writeFileSync(preload,`import {commandLineV1} from ${JSON.stringify(join(import.meta.dir,"../🟦️.ts"))};console.log("LINE "+commandLineV1());`);
  const line=spawnSync(process.execPath,["test","--preload",preload,...files.map(file=>"./"+basename(file))],{cwd:root,encoding:"utf8"}).stdout;
  for(const file of files)expect(line).toContain(basename(file).normalize("NFC"));
  expect(commandLineV1()).toContain("test");
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

test("a process is confined unless its test brings a sandbox or an exception is switched on",()=>{
 const real=policy.exceptions.find(row=>row.environment!==undefined)!,own=policy.kernel.sandboxed[0]!;
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/🧪️tests/🟦️.ts"+" /x/last.test.ts",{})).toBe(true);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+own+" /x/last.test.ts",{})).toBe(false);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+real.test+" /x/last.test.ts",{})).toBe(true);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+real.test+" /x/last.test.ts",real.environment)).toBe(false);
 expect(kernelGuardsV1("linux","bun test /x/first.test.ts "+"/x/🧪️tests/🟦️.ts"+" /x/last.test.ts",{})).toBe(false);
});

test("a guard that cannot be set says why in both languages, and an exempt process is not touched",async()=>{
 const said:string[]=[],base={platform:"darwin",line:()=>"bun test x",environment:{},say:(line:string)=>{said.push(line);}};
 expect(await guardServicesByKernelV1({...base,confine:async()=>"no library"})).toBe("missing");
 expect(said).toHaveLength(2);for(const line of said)expect(line).toContain("no library");
 expect(await guardServicesByKernelV1({...base,platform:"linux",confine:async()=>{throw Error("called");}})).toBe("exempt");
 expect(await confineProcessV1(policy.kernel.programs,"/semio-no-such-library.dylib")).toBeDefined();
});
