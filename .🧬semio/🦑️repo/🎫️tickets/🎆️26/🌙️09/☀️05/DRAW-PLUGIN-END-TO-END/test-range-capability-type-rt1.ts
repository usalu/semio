/** 🧪 Checks staged generated capability type and its schema projection agree. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs")),ts=require("typescript");
const root=".cache/rt1/tree/🧰️framework/🔨️modules";
const generated=readFileSync(resolve(root,"🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts"),"utf8");
const projection=readFileSync(resolve(root,"🧬️schema/📽️projection/🧾️rows-a-h/🦀️.rs"),"utf8");
const line=generated.split("\n").find(x=>x.startsWith("export type CapabilityExecution ="));assert(line&&projection.includes(line));
const code=`type PreviewMode=string; type UndoMode={kind:string}; type IdempotencyMode=string; type ExecutionClass=string;
${line.replace("export ","")}
const old:CapabilityExecution={preview:"none",undo:{kind:"none"},idempotency:"none",expectedRevision:false,cancellable:false,class:"interactive",interactiveJob:"migrated"};
const next:CapabilityExecution={...old,resultProtocol:"tree-range-ready-v1"};
// @ts-expect-error invalid marker type
const bad:CapabilityExecution={...old,resultProtocol:42};`;
const name=resolve(".cache/rt1-capability-fragment.ts"),options={strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext};
const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host),read=host.readFile.bind(host),exists=host.fileExists.bind(host);
host.getSourceFile=(file:any,lang:any,...rest:any[])=>file===name?ts.createSourceFile(file,code,lang,true):get(file,lang,...rest);
host.readFile=(file:any)=>file===name?code:read(file);host.fileExists=(file:any)=>file===name||exists(file);
const program=ts.createProgram([name],options,host),errors=ts.getPreEmitDiagnostics(program);assert.deepEqual(errors.map((e:any)=>ts.flattenDiagnosticMessageText(e.messageText,"\n")),[]);
console.log("PASS staged generated capability type + projection TypeScript fragment");

const descriptor=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts"),"utf8");
const first=descriptor.indexOf("function verifiedTreeRangeCapabilityV1"),last=descriptor.indexOf("/** 📜️ Strictly admits",first);assert(first>=0&&last>first);
const snippet=`type PackValue=null|boolean|number|string|Uint8Array|readonly PackValue[]|{readonly [key:string]:PackValue};
type DocumentExecutionTargetLeaseFieldsV1={package:{packageId:string;pluginId:string};surface:{appId:string;role:string}};
declare function isPackInteger(value:unknown):boolean;
${descriptor.slice(first,last)}`;
const name2=resolve(".cache/rt1-descriptor-fragment.ts"),get2=host.getSourceFile.bind(host),read2=host.readFile.bind(host),exists2=host.fileExists.bind(host);
host.getSourceFile=(file:any,lang:any,...rest:any[])=>file===name2?ts.createSourceFile(file,snippet,lang,true):get2(file,lang,...rest);
host.readFile=(file:any)=>file===name2?snippet:read2(file);host.fileExists=(file:any)=>file===name2||exists2(file);
const errors2=ts.getPreEmitDiagnostics(ts.createProgram([name2],options,host));assert.deepEqual(errors2.map((e:any)=>ts.flattenDiagnosticMessageText(e.messageText,"\n")),[]);
console.log("PASS staged verified descriptor helper TypeScript fragment");
