import {expect,test} from "bun:test";
import Ajv from "ajv";
import cancellations from "./cancellation.json" with {type:"json"};
import managedProgress from "./managed-progress.json" with {type:"json"};
import managedProgressSchema from "./managed-progress.schema.json" with {type:"json"};
import {testFileTextV1} from "../../📖️texts/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {TOOL_SETUP_V1} from "../../../🧰️tool-setup/🟦️.ts";
import {renderTestFileResultV1,testFileNeedV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileResultV1} from "../../🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {ensureTestFileNeedsV1,holdsTypeScriptV1,machineTestFileNeedsPortsV1,memoryHeadroomMetV1,type TestFileNeedsPortsV1} from "../🟦️.ts";

const root=(()=>{let directory=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const rules=policy as TestFilePolicyV1,signal=new AbortController().signal;

const machine=(input:Readonly<{platform?:NodeJS.Platform;tools?:string[];provisionable?:string[];system?:string[];conditions?:string[]}>={}):Readonly<{ports:TestFileNeedsPortsV1;log:string[]}>=>{
 const log:string[]=[],have=new Set(input.tools??[]);
 return{log,ports:{
  platform:input.platform??"darwin",
  async present(ids){log.push("present "+ids.join(","));return ids.filter(id=>have.has(id));},
  async provision(ids){log.push("provision "+ids.join(","));for(const id of ids)if((input.provisionable??[]).includes(id))have.add(id);},
  async system(name){log.push("system "+name);return(input.system??[]).includes(name);},
  async condition(name){log.push("condition "+name);return(input.conditions??[]).includes(name);},
 }};
};

test("the declared needs satisfy their closed schema under the in-repo validator and under Ajv, and both refuse the same mutations",()=>{
 expect(validateTestFileDocumentV1("Policy",policy)).toEqual([]);
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 const mutations:Record<string,(value:any)=>void>={extraNeed:value=>{value.needs.files[0].extra=1;},noFile:value=>{delete value.needs.files[0].file;},badTool:value=>{value.needs.files[0].managed=["Not A Tool"];},badKind:value=>{value.needs.conditions["dependency-image-headroom"].kind="free-beer";},badPlatform:value=>{value.needs.system.sw_vers.platforms=["plan9"];},noNeeds:value=>{delete value.needs;},badPointer:value=>{value.needs.conditions["dependency-image-headroom"].reference.pointer="partitions";}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(policy));mutate(copy);
  expect(check(copy),name+" ajv").toBe(false);
  expect(validateTestFileDocumentV1("Policy",copy).length,name+" in-repo").toBeGreaterThan(0);
 }
});

test("the memory headroom is met exactly when the free memory covers the request on top of the floor, and the Cargo admission test declares it",()=>{
 const rule=rules.needs.conditions["cargo-orchestration-headroom" as keyof typeof rules.needs.conditions] as unknown as {megabytes:number;floorMegabytes:number},mebibyte=1048576;
 expect(memoryHeadroomMetV1((rule.megabytes+rule.floorMegabytes)*mebibyte,rule)).toBe(true);
 expect(memoryHeadroomMetV1((rule.megabytes+rule.floorMegabytes)*mebibyte-1,rule)).toBe(false);
 expect(memoryHeadroomMetV1(0,{megabytes:1})).toBe(false);
 expect(memoryHeadroomMetV1(mebibyte,{megabytes:1})).toBe(true);
 const need=testFileNeedV1("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🟦️.ts",rules);
 expect(need?.conditions).toEqual(["cargo-orchestration-headroom"]);
 expect(need?.managed).toEqual(["rust"]);
});

test("every declared file exists",()=>{
 for(const need of rules.needs.files)expect(existsSync(join(root,need.file)),need.file).toBe(true);
});

test("every declared need names something declared: a managed tool of the repository tool setup, a system tool and a condition of the table",()=>{
 const managed=new Set(TOOL_SETUP_V1.tools.map(row=>row.id));
 expect(rules.needs.files.length).toBeGreaterThanOrEqual(3);
 for(const need of rules.needs.files as readonly {file:string;managed?:string[];system?:string[];conditions?:string[]}[]){
  for(const id of need.managed??[])expect(managed.has(id),id).toBe(true);
  for(const name of need.system??[])expect(Object.keys(rules.needs.system)).toContain(name);
  for(const name of need.conditions??[])expect(Object.keys(rules.needs.conditions)).toContain(name);
 }
 expect(rules.needs.files.map(row=>row.file)).toEqual([...new Set(rules.needs.files.map(row=>row.file))]);
 expect(testFileNeedV1(rules.needs.files[0]!.file)).toEqual(rules.needs.files[0]);
 expect(testFileNeedV1("nothing/declared.ts")).toBeUndefined();
});

test("a file whose source launches Chromium needs the pinned browser, and one that does not needs nothing",()=>{
 const managed=new Set(TOOL_SETUP_V1.tools.map(row=>row.id));
 for(const row of rules.needs.sources)for(const id of row.managed)expect(managed.has(id),id).toBe(true);
 const file="🧰️framework/x/🧪️tests/🟦️.ts";
 const part=(...words:string[])=>words.join("");
 for(const source of ["import {"+part("launch","Chromium")+"} from \"../x\";","import {chromium} from \""+part("play","wright")+"\";","await chromium."+part("lau","nch")+"({});","await "+part("launchBrowser","V1")+"();"])expect(testFileNeedV1(file,rules,source),source).toEqual({file,managed:["chromium"]});
 for(const source of ['import {test} from "vitest";','const chromiumNote = "chromium is a browser";'])expect(testFileNeedV1(file,rules,source),source).toBeUndefined();
 expect(testFileNeedV1(file,rules)).toBeUndefined();
});

test("a file whose source asks for the pinned Python needs uv and the interpreter provisioned on demand, and one that only names Python in text needs nothing",()=>{
 const file="🧰️framework/x/🧪️tests/🟦️.ts",part=(...words:string[])=>words.join("");
 for(const source of ["const python="+part("testPython","V1")+"();","await "+part("managedTest","PythonV1")+"();","const path="+part("requirePinnedTest","ToolV1")+"(\"python\");","const path="+part("testTool","PathV1")+"('python');"])expect(testFileNeedV1(file,rules,source),source).toEqual({file,managed:["uv","python"]});
 for(const source of ['const text = "python is a language";',"const path="+part("testTool","PathV1")+'("ripgrep");'])expect(testFileNeedV1(file,rules,source),source).toBeUndefined();
});

test("a machine that has the managed tools runs the file as it is; a missing one is provisioned through the tool setup first and checked again",async()=>{
 const have=machine({tools:["cargo-nextest"]});
 expect(await ensureTestFileNeedsV1({file:"a",managed:["cargo-nextest"]},have.ports,signal,rules)).toEqual({met:true,provisioned:[]});
 expect(have.log,"nothing is provisioned that is already there").toEqual(["present cargo-nextest"]);
 const bare=machine({provisionable:["cargo-nextest","rust"]});
 expect(await ensureTestFileNeedsV1({file:"a",managed:["cargo-nextest","rust"]},bare.ports,signal,rules)).toEqual({met:true,provisioned:["cargo-nextest","rust"]});
 expect(bare.log).toEqual(["present cargo-nextest,rust","provision cargo-nextest,rust","present cargo-nextest,rust"]);
 const half=machine({tools:["rust"],provisionable:["cargo-nextest"]});
 expect(await ensureTestFileNeedsV1({file:"a",managed:["rust","cargo-nextest"]},half.ports,signal,rules)).toEqual({met:true,provisioned:["cargo-nextest"]});
 expect(half.log[1]).toBe("provision cargo-nextest");
});

test("a managed tool that stays missing after the tool setup is named, a thrown setup counts as missing, and system tools and conditions are never provisioned",async()=>{
 const stuck=machine({provisionable:[]});
 expect(await ensureTestFileNeedsV1({file:"a",managed:["cargo-nextest"]},stuck.ports,signal,rules)).toEqual({met:false,unmet:[{kind:"managed",id:"cargo-nextest"}],provisioned:[]});
 const throwing=machine(),failing:TestFileNeedsPortsV1={...throwing.ports,provision:async()=>{throw Error("offline");}};
 expect(await ensureTestFileNeedsV1({file:"a",managed:["go"]},failing,signal,rules)).toMatchObject({met:false,unmet:[{kind:"managed",id:"go"}]});
 const bare=machine();
 expect(await ensureTestFileNeedsV1({file:"a",system:["sw_vers"],conditions:["dependency-image-headroom"]},bare.ports,signal,rules)).toEqual({met:false,unmet:[{kind:"system",id:"sw_vers"},{kind:"condition",id:"dependency-image-headroom"}],provisioned:[]});
 expect(bare.log.some(line=>line.startsWith("provision"))).toBe(false);
 const equipped=machine({system:["sw_vers"],conditions:["dependency-image-headroom"]});
 expect(await ensureTestFileNeedsV1({file:"a",system:["sw_vers"],conditions:["dependency-image-headroom"]},equipped.ports,signal,rules)).toEqual({met:true,provisioned:[]});
});

test("a need that does not apply on this platform or is not declared is unmet, never guessed: sw_vers off macOS, an unknown condition, an unknown system tool",async()=>{
 const linux=machine({platform:"linux",system:["sw_vers"],conditions:["dependency-image-headroom"]});
 expect(await ensureTestFileNeedsV1({file:"a",system:["sw_vers"],conditions:["dependency-image-headroom"]},linux.ports,signal,rules)).toMatchObject({met:false,unmet:[{kind:"system",id:"sw_vers"},{kind:"condition",id:"dependency-image-headroom"}]});
 expect(linux.log,"nothing is asked on a platform the need does not apply to").toEqual([]);
 const any=machine({system:["nope"],conditions:["nope"]});
 expect(await ensureTestFileNeedsV1({file:"a",system:["nope"],conditions:["nope"]},any.ports,signal,rules)).toMatchObject({met:false,unmet:[{kind:"system",id:"nope"},{kind:"condition",id:"nope"}]});
});

test("a machine without a repo binary has no managed tool and can provision none; the case-sensitivity and headroom conditions answer from the volume, a missing reference is unmet",async()=>{
 const ports=machineTestFileNeedsPortsV1({root,repo:undefined,environment:{},platform:"darwin"});
 expect(await ports.present(["cargo-nextest"],signal)).toEqual([]);
 await ports.provision(["cargo-nextest"],signal);
 const cancelled=AbortSignal.abort(Error("tool check cancelled"));
 await expect(ports.present(["cargo-nextest"],cancelled)).rejects.toThrow("tool check cancelled");
 await expect(ports.provision(["cargo-nextest"],cancelled)).rejects.toThrow("tool check cancelled");
 expect(await ports.system("this-program-does-not-exist-h159",[])).toBe(false);
 expect(await ports.condition("x",{kind:"volume-headroom",reference:{file:"nothing/missing.json",pointer:"/a"},extraGibibytes:0} as never)).toBe(false);
 expect(await ports.condition("x",{kind:"volume-headroom",reference:{file:"package.json",pointer:"/nothing"},extraGibibytes:0} as never)).toBe(false);
 const cased=await ports.condition("x",{kind:"case-sensitive-file-system"} as never);
 expect(cased).toBe(process.platform==="linux");
});

test("a row that was not verified is rendered as such in both languages, and a row that ran here says so and why; both satisfy the closed result schema",()=>{
 const row={file:"a.ts",mode:"plain" as const,table:null,suite:"plain",seconds:0};
 const result:TestFileResultV1={version:1,status:"incomplete",seconds:1,bail:false,counts:{passed:1,failed:0,skipped:1,notRun:0},files:[{...row,status:"skipped",error:"x",unverified:[{kind:"managed",id:"cargo-nextest"},{kind:"system",id:"sw_vers"}]},{...row,file:"b.ts",status:"passed",seconds:2,pass:3,fail:0,ranHere:"fleet-store-full"}]};
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
 const en=renderTestFileResultV1(result,"en"),de=renderTestFileResultV1(result,"de");
 expect(en).toContain("NOT VERIFIED (no capable worker)  a.ts (plain): managed tool cargo-nextest, system tool sw_vers");
 expect(de).toContain("NICHT VERIFIZIERT (kein fähiger Worker)  a.ts (plain): verwaltetes Werkzeug cargo-nextest, Systemwerkzeug sw_vers");
 expect(en).toContain("ran HERE (not on a worker): fleet-store-full");
 expect(de).toContain("lief HIER (nicht auf einem Worker): fleet-store-full");
 expect(validateTestFileDocumentV1("Result",{...result,files:[{...result.files[0],unverified:[]}]}).length).toBeGreaterThan(0);
 expect(validateTestFileDocumentV1("Result",{...result,files:[{...result.files[0],unverified:[{kind:"magic",id:"x"}]}]}).length).toBeGreaterThan(0);
});

test("the source-roots condition is met exactly when every root the declaration names holds TypeScript source, and the real-workspace test files of the build library ask for it on the roots of the declared fixture",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"needs-roots-")));
 try{
  for(const [path,text] of [["full/deep/er/a.ts","export {};"],["typed/x.mts","export {};"],["manifests/package.json","{}"],["mods/node_modules/p/i.ts","export {};"],["empty/.keep",""],["declaration.json",JSON.stringify({roots:["full"]})]] as const){mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);}
  const ports=machineTestFileNeedsPortsV1({root:base,repo:undefined,environment:{},platform:"linux"}),rule=(file:string)=>({kind:"source-roots",reference:{file,pointer:"/roots"}}) as never;
  const table:readonly (readonly [readonly string[],boolean])[]=[[["full"],true],[["full","typed"],true],[["typed","full","manifests"],false],[["manifests"],false],[["empty"],false],[["mods"],false],[["absent"],false],[[],false]];
  for(const [roots,expected] of table){
   writeFileSync(join(base,"declaration.json"),JSON.stringify({roots}));
   expect(await ports.condition("x",rule("declaration.json")),roots.join(",")).toBe(expected);
   expect(roots.length>0&&(await Promise.all(roots.map(name=>holdsTypeScriptV1(join(base,name))))).every(Boolean),"the walk of "+roots.join(",")).toBe(expected);
  }
  expect(await ports.condition("x",rule("nothing/missing.json"))).toBe(false);
  writeFileSync(join(base,"declaration.json"),JSON.stringify({roots:"full"}));
  expect(await ports.condition("x",rule("declaration.json")),"a pointer that is no list").toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
 const declared=rules.needs.conditions["declared-source-roots" as keyof typeof rules.needs.conditions] as unknown as {kind:string;reference:{file:string;pointer:string}};
 expect(declared.kind).toBe("source-roots");
 expect(declared.reference.pointer).toBe("/sourceRoots");
 const fixture=JSON.parse(readFileSync(join(root,declared.reference.file),"utf8")) as {sourceRoots:string[]};
 expect(fixture.sourceRoots.length).toBeGreaterThan(0);
 const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧪️tests";
 const asked:readonly (readonly [string,readonly string[]])[]=[[library+"/🧾️inventory/🟦️.ts",["declared-source-roots"]],[library+"/🕸️graph-owners/🟦️.ts",["declared-source-roots","real-graph-headroom"]]];
 for(const [file,conditions] of asked){
  const need=testFileNeedV1(file,rules);
  expect(need?.conditions,file).toEqual(conditions);
  expect(need?.managed,file).toBeUndefined();
 }
 expect(rules.needs.conditions["real-graph-headroom" as keyof typeof rules.needs.conditions]).toMatchObject({kind:"memory-headroom"});
});

test("cancellation stops the prerequisite sequence at the observed stage", async()=>{
 for(const row of cancellations){
  const controller=new AbortController(), visited:string[]=[], reason=new Error("test cancelled");
  const visit=(stage:string)=>{visited.push(stage);if(stage===row.cancelAfter)controller.abort(reason);};
  if(row.cancelAfter==="before")controller.abort(reason);
  const ports:TestFileNeedsPortsV1={
   platform:"darwin",
   async system(){visit("system");return true;}, async condition(){visit("condition");return true;},
   async present(){visit(visited.includes("present")?"recheck":"present");return [];},
   async provision(){visit("provision");},
  };
  const need={file:"sample",system:["sw_vers"],conditions:["tracked-checkout"],managed:["rust"]};
  await expect(ensureTestFileNeedsV1(need,ports,controller.signal,rules)).rejects.toThrow(reason.message);
  expect(visited).toEqual(row.visited);
 }
});

test("an active system tool probe can be cancelled while the command is still running", async()=>{
 const directory=mkdtempSync(join(tmpdir(),"needs-system-"));
 const controller=new AbortController(),ready=join(directory,"ready");
 const ports=machineTestFileNeedsPortsV1({root:directory,repo:undefined,environment:process.env});
 const probe=ports.system(process.execPath,["-e","require('node:fs').writeFileSync(process.argv[1],'ready');setInterval(()=>{},1000)",ready],controller.signal);
 try{
  const until=Date.now()+3000;
  while(!existsSync(ready)&&Date.now()<until)await new Promise(resolve=>setTimeout(resolve,10));
  expect(existsSync(ready)).toBe(true);
  controller.abort(Error("stopped by developer"));
  await expect(probe).rejects.toThrow("stopped by developer");
 }finally{controller.abort();await probe.catch(()=>{});rmSync(directory,{recursive:true,force:true});}
});

test("managed tool progress is visible while verification waits and stops when it ends",async()=>{
 expect(new Ajv({strict:false}).compile(managedProgressSchema)(managedProgress)).toBe(true);
 const events:string[]=[], wake: {done?:()=>void}={}, release: {done?:()=>void}={};
 const waiting=new Promise<void>(resolve=>{wake.done=resolve;}), gate=new Promise<void>(resolve=>{release.done=resolve;});
 const ports:TestFileNeedsPortsV1={...machine().ports,present:async ids=>{await gate;return ids;}};
 const run=ensureTestFileNeedsV1({file:managedProgress.file,managed:managedProgress.tools},ports,signal,rules,{intervalMilliseconds:5,report:event=>{events.push(event.phase+":"+event.state);if(event.state==="waiting")wake.done?.();}});
 try{await Promise.race([waiting,Bun.sleep(500).then(()=>{throw Error("managed progress did not arrive");})]);}finally{release.done?.();}
 expect(await run).toEqual({met:true,provisioned:[]});
 expect(events).toEqual(managedProgress.events.map(event=>event.phase+":"+event.state));
 for(const language of ["en","de"] as const)expect(testFileTextV1(language,"run.needs-verify",{file:managedProgress.file,tools:managedProgress.tools.join(", ")})).toBe(managedProgress.languages[language]);
});

test("managed prerequisite progress stops on cancellation",async()=>{
 const controller=new AbortController(),events:string[]=[],reason=new Error("cancelled prerequisite");
 const ports:TestFileNeedsPortsV1={...machine().ports,present:async(_ids,signal)=>new Promise((_resolve,reject)=>{signal.addEventListener("abort",()=>reject(signal.reason),{once:true});})};
 const run=ensureTestFileNeedsV1({file:managedProgress.file,managed:managedProgress.tools},ports,controller.signal,rules,{intervalMilliseconds:5,report:event=>{events.push(event.phase+":"+event.state);if(event.state==="waiting")controller.abort(reason);}});
 await expect(run).rejects.toThrow(reason.message);
 const count=events.length;await Bun.sleep(20);
 expect(events).toEqual(managedProgress.events.map(event=>event.phase+":"+event.state));expect(events.length).toBe(count);
});

test("the test-file runner reports managed verification before capacity in both languages",async()=>{
 const {runTestFileRoutesV1}=await import("../../🏃️run/🟦️.ts");
 for(const language of ["en","de"] as const){
  const controller=new AbortController(),reason=new Error("stop verification"),notices:string[]=[],wakeup:{done?:()=>void}={};let admitted=0;
  const started=new Promise<void>(resolve=>{wakeup.done=resolve;});
  const ports:TestFileNeedsPortsV1={...machine().ports,present:async(_ids,signal)=>new Promise((_resolve,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}))};
  const route={file:managedProgress.file,mode:"go",table:null,suite:"go-test",runsOnHost:true,budgetMs:1000,runner:"go-test"};
  const run=runTestFileRoutesV1(root,[route] as never,{bail:false,json:true,language},{tables:new Map(),needs:ports,capacitySignal:controller.signal,notice:line=>{notices.push(line);wakeup.done?.();},capacity:async()=>{admitted++;throw Error("unexpected admission");}});
  await started;expect(notices[0]).toBe(managedProgress.languages[language]);expect(admitted).toBe(0);controller.abort(reason);await expect(run).rejects.toThrow(reason.message);
 }
});

test("managed prerequisite progress distinguishes verification and provisioning",async()=>{
 const events:string[]=[],fixture=machine({provisionable:managedProgress.tools});
 expect(await ensureTestFileNeedsV1({file:managedProgress.file,managed:managedProgress.tools},fixture.ports,signal,rules,{report:event=>events.push(event.phase+":"+event.state)})).toEqual({met:true,provisioned:managedProgress.tools});
 expect(events).toEqual(managedProgress.provisionEvents.map(event=>event.phase+":"+event.state));
});

test("managed prerequisite wait notices are bounded",async()=>{
 const events:string[]=[], wake:{done?:()=>void}={}, release:{done?:()=>void}={};
 const ready=new Promise<void>(resolve=>{wake.done=resolve;}),gate=new Promise<void>(resolve=>{release.done=resolve;});
 const ports:TestFileNeedsPortsV1={...machine().ports,present:async ids=>{await gate;return ids;}};
 const run=ensureTestFileNeedsV1({file:managedProgress.file,managed:managedProgress.tools},ports,signal,rules,{intervalMilliseconds:5,report:event=>{events.push(event.state);if(events.length===9)wake.done?.();}});
 try{await Promise.race([ready,Bun.sleep(1000).then(()=>{throw Error("bounded notices did not arrive");})]);await Bun.sleep(20);expect(events).toEqual(["started",...Array(8).fill("waiting")]);}finally{release.done?.();await run;}
});
