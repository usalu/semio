import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {lstat,mkdtemp,realpath,rm,symlink} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {verifyProcessReceiptV1} from "./receipt";
import contract from "./stage-contract.json";
import {openProcessMatrixArtifactsV1,planProcessCasesV1,requireRetainedBrowserOwnerV1,runRetainedProcessAcceptanceV1} from "./stage";

test("Process matrix artifacts are created on a cold checkout and reject aliased directories",async()=>{
 const root=await realpath(await mkdtemp(join(tmpdir(),"semio-matrix-root-")));
 try{
  const destination=join(root,"process-matrix"), alias=join(root,"alias");
  expect(await openProcessMatrixArtifactsV1(root,destination)).toBe(destination);
  expect(await openProcessMatrixArtifactsV1(root,destination)).toBe(destination);
  expect((await lstat(destination)).isDirectory()).toBe(true);
  await symlink(destination,alias,process.platform==="win32"?"junction":"dir");
  await expect(openProcessMatrixArtifactsV1(root,alias)).rejects.toThrow();
  await expect(openProcessMatrixArtifactsV1(root,join(alias,"escaped"))).rejects.toThrow();
  await expect(lstat(join(destination,"escaped"))).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});

test("retained browser stage plans exactly the four journeys in both locales",()=>{
 const schema={type:"object",required:["version","maxReportBytes","readBudgetMilliseconds","packages","journeys","locales"],properties:{version:{const:1},maxReportBytes:{type:"integer",minimum:1},readBudgetMilliseconds:{type:"integer",minimum:1},journeys:{type:"array",minItems:4,maxItems:4,uniqueItems:true},locales:{type:"array",minItems:2,maxItems:2,uniqueItems:true}}};expect(new Ajv().validate(schema,contract)).toBe(true);
 const rows=planProcessCasesV1("http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out","/test/admin");
 expect(rows.map(row=>row.tag)).toEqual(["edit-en","edit-de","cross-undo-en","cross-undo-de","concurrent-en","concurrent-de","reconnect-en","reconnect-de"]);
 expect(rows.every(row=>row.args.includes("--admin-capability")&&row.args.includes("3d.process")&&row.args.includes("--edit-witness-module"))).toBe(true);
 expect(()=>planProcessCasesV1("https://example.com","http://127.0.0.1:6031","/test/out","/test/admin")).toThrow();
});

test("browser stage verifies all actual report bytes and stops at the first refusal",async()=>{
 const source=readFileSync(new URL("./stage.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("stage.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="runProcessCasesV1");if(!fn)throw Error("Process browser stage missing");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const ticket=new URL("../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/",import.meta.url),load=(name:string)=>JSON.parse(readFileSync(new URL(name,ticket),"utf8")),peer=load("process-two-peer-receipts.json");
 const vectors:any={edit:load("process-two-client-edit.json").report,reconnect:load("process-two-client-reconnect.json").report,concurrent:peer.concurrent.report,"cross-undo":peer.crossUndo.report};
 const cases=planProcessCasesV1("http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out","/test/admin"),controller=new AbortController(),control={signal:controller.signal},session={sourceRoot:"/test/source",capabilityPath:"/test/admin"};let calls=0,broken=false,abortFirst=false;
 const read=async(path:string)=>{const row=cases.find(row=>path.includes("/"+row.tag+"/"))!;const report=structuredClone(vectors[row.journey]);report.tag=row.tag;report.serves=["http://127.0.0.1:6031/","http://127.0.0.1:6031/"];report.locale=row.locale==="en"?"en-US":"de-DE";if(row.journey==="concurrent"){report.rows[0].checks["Both share a split baseline"].detail.locale=row.locale;report.rows[0].checks["Concurrent edits converge"].detail.locale=row.locale;}if(broken&&row.tag==="cross-undo-en")report.rows[0].pass=false;return {bytes:new TextEncoder().encode(JSON.stringify(report)),claim:{sha256:"a".repeat(64)}};};
 const custody={};const run=new Function("withScriptInvocationSignalV1","checkResourceLeaseControl","requireRetainedHubChildCustodyV1","publication","planProcessCasesV1","readReport","verifyProcessReceiptV1","join",code+";return runProcessCasesV1")(async(inv:unknown,_signal:unknown,body:Function)=>body(inv),(value:any)=>value.signal.throwIfAborted(),(value:unknown)=>expect(value).toBe(custody),()=>{},planProcessCasesV1,read,verifyProcessReceiptV1,(...parts:string[])=>parts.join("/"));
 const renderer=new AbortController();let abortRenderer=false;const browser={runRetainedTwoHumanCliV1:async(_inv:unknown,held:unknown,out:string,_args:unknown,joined:any)=>{expect(held).toBe(custody);expect(out).toBe("/test/out");expect(joined.origin).toBe("http://127.0.0.1:6031");expect(joined.signal).toBe(renderer.signal);calls++;if(abortFirst)controller.abort();if(abortRenderer)renderer.abort();}};const accepted=await run(session,control,{},"http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out",browser,custody,renderer.signal);expect(accepted).toHaveLength(8);expect(calls).toBe(8);
 broken=true;calls=0;await expect(run(session,control,{},"http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out",browser,custody,renderer.signal)).rejects.toThrow("cross-undo-en");expect(calls).toBe(3);
 broken=false;calls=0;abortRenderer=true;await expect(run(session,control,{},"http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out",browser,custody,renderer.signal)).rejects.toThrow();expect(calls).toBe(1);
 abortRenderer=false;calls=0;abortFirst=true;const nextRenderer=new AbortController();await expect(run(session,control,{},"http://127.0.0.1:6030","http://127.0.0.1:6031","/test/out",{runRetainedTwoHumanCliV1:async()=>{calls++;controller.abort();}},custody,nextRenderer.signal)).rejects.toThrow();expect(calls).toBe(1);
});

test("matrix entry refuses a fabricated Hub owner before opening artifacts",async()=>{
 await expect(runRetainedProcessAcceptanceV1({} as never,{} as never,{hub:"http://127.0.0.1:6030",sourceDigest:"a".repeat(64),artifactDirectory:"/not-opened"},{} as never)).rejects.toThrow("Actual retained Hub owner required");
});

test("a Hub owner must provide a concrete retained session method",async()=>{
 const {DevLocalHubScript}=await import("../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts");
 const owner=Object.create(DevLocalHubScript.prototype);Object.defineProperty(owner,"withRetainedSession",{value:undefined});
 await expect(runRetainedProcessAcceptanceV1(owner,{} as never,{hub:"invalid",sourceDigest:"a".repeat(64),artifactDirectory:"/not-opened"},{} as never)).rejects.toThrow("Actual retained Hub owner required");
});

test("the retained stage admits the actual joined browser owner",async()=>{
 expect(()=>requireRetainedBrowserOwnerV1({})).toThrow("Held source retained browser owner required");
 expect(()=>requireRetainedBrowserOwnerV1({TWO_HUMAN_RETAINED_ROOTS_CONTRACT_V1:1,runRetainedTwoHumanCliV1:()=>{}})).toThrow("Retained joined browser session required");
 const browser=await import("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts");
 expect(()=>requireRetainedBrowserOwnerV1(browser)).not.toThrow();
});
