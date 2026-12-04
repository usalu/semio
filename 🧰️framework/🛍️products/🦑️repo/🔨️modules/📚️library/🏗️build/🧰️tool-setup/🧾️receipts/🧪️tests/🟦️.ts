/** 🧾️ Law: a receipt vouches for a tool only for the identity it recorded; the rule agrees with its language-agnostic fixture and an independent Python implementation, receipts survive a stopped stage and the setup resumes at the tool that did not finish: the verified tools are not verified again, the waiting tool is. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {setupToolsV1,type ToolContextV1,type ToolRowV1} from "../../🟦️.ts";
import {TOOL_RECEIPT_POLICY_V1,fileToolReceiptStoreV1,toolReceiptCurrentV1,type ToolReceiptV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,python=testPythonV1();

test("the receipt rule agrees with the fixture and with the independent Python implementation",()=>{
 expect(python,"a Python 3 interpreter is required for the independent implementation").not.toBeNull();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as boolean[];
 const base=fixture.receipt as ToolReceiptV1;
 fixture.rows.forEach((row,index)=>{
  const receipt=row.receipt===null?undefined:{...base,...row.receipt} as ToolReceiptV1,probe={id:base.id,pin:base.pin,fingerprint:base.fingerprint as string|undefined,...row.probe as Record<string,unknown>} as Parameters<typeof toolReceiptCurrentV1>[1];
  const fingerprint=(row.probe as {fingerprint?:string|null}).fingerprint;
  const actual=toolReceiptCurrentV1(receipt,{...probe,fingerprint:fingerprint===null?undefined:probe.fingerprint},{maximumAgeMilliseconds:fixture.maximumAgeMilliseconds});
  expect(actual,row.name).toBe(row.current);expect(oracle[index],row.name).toBe(row.current);
 });
 expect(TOOL_RECEIPT_POLICY_V1.maximumAgeMilliseconds).toBe(fixture.maximumAgeMilliseconds);
});

test("the file store keeps receipts and queue markers, refuses what is not closed and never reads another tool's document",()=>{
 const store=fileToolReceiptStoreV1(join(mkdtempSync(join(tmpdir(),"receipts-")),"receipts")),receipt=fixture.receipt as ToolReceiptV1;
 expect(store.read("tectonic")).toBeUndefined();
 store.write(receipt);expect(store.read("tectonic")).toEqual(receipt);expect(store.read("node")).toBeUndefined();
 expect(store.queuedSince("tectonic")).toBeUndefined();
 store.queue("tectonic",1796290000123);expect(store.queuedSince("tectonic")).toBe(1796290000123);
 store.release("tectonic");expect(store.queuedSince("tectonic")).toBeUndefined();store.release("tectonic");
 expect(()=>store.read("../x")).toThrow();
});

test("a document that is not a closed receipt is no receipt",()=>{
 const directory=mkdtempSync(join(tmpdir(),"receipts-")),store=fileToolReceiptStoreV1(directory);
 writeFileSync(join(directory,"tectonic.json"),JSON.stringify({...fixture.receipt,extra:1}));expect(store.read("tectonic")).toBeUndefined();
 writeFileSync(join(directory,"tectonic.json"),"{ not json");expect(store.read("tectonic")).toBeUndefined();
 writeFileSync(join(directory,"tectonic.json"),JSON.stringify({...fixture.receipt,id:"node"}));expect(store.read("tectonic")).toBeUndefined();
 expect(readFileSync(join(directory,"tectonic.json"),"utf8")).toContain("node");
});

const plain=(id:string,pin:string)=>({id,summary:{en:id,de:id},pin:{format:"value",value:pin},probe:{mode:"version",arguments:["--version"],pattern:"(\\d+\\.\\d+\\.\\d+)"},locate:[{kind:"path",names:[id],directories:["/bin"]}],setup:{kind:"bootstrap"}}) as unknown as ToolRowV1;
const hooked=(id:string,pin:string)=>({id,summary:{en:id,de:id},pin:{format:"value",value:pin},probe:{mode:"hook",arguments:[],pattern:""},locate:[{kind:"hook"}],setup:{kind:"script",script:"print/script.ts",prepare:["prepare"],verify:["verify"]}}) as unknown as ToolRowV1;
const context=(hook:ToolContextV1["hook"],probes:string[]):ToolContextV1=>Object.freeze({
 root:"/repo",toolsRoot:"/repo/.cache/b/t/m",platform:"linux" as NodeJS.Platform,environment:{SEMIO_LANGUAGE:"en",PATH:"/usr/bin"},home:"/home/dev",
 read:()=>"",exists:()=>true,list:()=>[],resolvePackage:()=>"/repo/x/package.json",
 capture:async(command:string)=>{probes.push(command);return "tool 1.2.3";},provisioned:()=>undefined,hook,
}) as unknown as ToolContextV1;

test("a stage that stopped at the waiting tool resumes there: the tools verified before keep their receipts and are not verified again",async()=>{
 const store=fileToolReceiptStoreV1(join(mkdtempSync(join(tmpdir(),"receipts-")),"receipts")),clock={now:1796290000000},probes:string[]=[],reached:string[]=[],lines:string[]=[];
 const receipts={store,fingerprint:(_row:ToolRowV1,location:string|null)=>location===null?undefined:`${location}:1`,now:()=>clock.now};
 const rows=[plain("alpha","1.2.3"),plain("beta","1.2.3"),hooked("gamma","0.16.9")];
 const run=(hook:ToolContextV1["hook"],list:readonly ToolRowV1[]=rows)=>setupToolsV1(list,context(hook,probes),async()=>undefined,AbortSignal.timeout(20000),line=>lines.push(line),undefined,{receipts});
 const held=await run(async row=>{reached.push(row.id);throw Object.assign(new Error("held by memory guard: wininit.exe"),{name:"ToolHookHeld"});}).then(()=>{throw Error("A typed refusal was expected");},(error:Error)=>error);
 expect(held.name).toBe("ToolHookHeld");expect(probes).toEqual(["/bin/alpha","/bin/beta"]);expect(reached).toEqual(["gamma"]);
 expect(store.read("alpha")).toMatchObject({pin:"1.2.3",found:"1.2.3",location:"/bin/alpha"});expect(store.read("beta")).toBeDefined();expect(store.read("gamma")).toBeUndefined();
 clock.now+=120000;lines.length=0;
 const reports=await run(async(row,pin)=>{reached.push(row.id);return {found:pin,location:"print/script.ts"};});
 expect(probes,"alpha and beta are not verified again").toEqual(["/bin/alpha","/bin/beta"]);expect(reached).toEqual(["gamma","gamma"]);
 expect(reports.map(report=>[report.id,report.status])).toEqual([["alpha","ok"],["beta","ok"],["gamma","ok"]]);
 expect(lines.filter(line=>line.includes("its receipt is current")).length).toBe(2);expect(lines.some(line=>line.includes("Verifying alpha"))).toBe(false);expect(lines.some(line=>line.includes("Verifying gamma"))).toBe(true);
 expect(lines.find(line=>line.includes("alpha")&&line.includes("receipt"))).toContain("Beleg");
 expect(store.read("gamma")).toMatchObject({pin:"0.16.9",location:"print/script.ts"});
 const third=await run(async()=>{throw new Error("a verified tool must not ask its hook");});
 expect(third.map(report=>report.status)).toEqual(["ok","ok","ok"]);expect(probes.length).toBe(2);
});

test("a receipt of another pin, a changed copy or a past maximum age does not skip the verification",async()=>{
 const store=fileToolReceiptStoreV1(join(mkdtempSync(join(tmpdir(),"receipts-")),"receipts")),clock={now:1796290000000},probes:string[]=[];
 let fingerprint="a:1";
 const receipts={store,fingerprint:(_row:ToolRowV1,location:string|null)=>location===null?undefined:fingerprint,now:()=>clock.now};
 const run=(row:ToolRowV1)=>setupToolsV1([row],context(async()=>({found:null,location:null}),probes),async()=>undefined,AbortSignal.timeout(20000),()=>undefined,undefined,{receipts});
 await run(plain("alpha","1.2.3"));expect(probes.length).toBe(1);
 await run(plain("alpha","1.2.3"));expect(probes.length,"current receipt").toBe(1);
 fingerprint="a:2";await run(plain("alpha","1.2.3"));expect(probes.length,"the copy changed").toBe(2);
 await run(plain("alpha","1.2"));expect(probes.length,"another pin").toBe(3);
 clock.now+=TOOL_RECEIPT_POLICY_V1.maximumAgeMilliseconds+1;await run(plain("alpha","1.2"));expect(probes.length,"past the maximum age").toBe(4);
});
