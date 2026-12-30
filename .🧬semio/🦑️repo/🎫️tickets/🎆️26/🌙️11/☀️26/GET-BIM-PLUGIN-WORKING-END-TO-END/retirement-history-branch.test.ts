import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import ts from "typescript";
import vectors from "./retirement-history-vectors.json";

const root=process.cwd(),ticket=import.meta.dir,elements=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const path="🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx",absolute=join(elements,path);
const descriptor=JSON.parse(readFileSync(join(ticket,"bim-deferred-renderer.json"),"utf8"));
const reviews=descriptor.reviews.filter((entry:{path:string})=>entry.path===absolute.slice(root.length+1));
if(reviews.length!==1)throw Error("Expected one exact transfer review");
const review=reviews[0];
if(review.report!=="document-transfer-ag-combined-signal-2051.md"||review.before!=="2ba18580b40e4a9e42a376422557d1f4f574f09b31a41d11ea7f69ebed222870"||review.after!=="8faee4fcd63d4b98e30320e8955fa0062b043175013197c0ef39eb9e20fe9a24"||review.reportHash!=="ad10e5606ec9ba29d79c7bb6f15501c0247f5a55a2bc9a1bfe5c9ae865db013c")throw Error("Unexpected reviewed descriptor");
const report=readFileSync(join(ticket,review.report),"utf8");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const {before,after,reportHash:reportPin}=review;
const requireHash=(file:string,pin:string)=>{const source=readFileSync(join(elements,file),"utf8");if(hash(source)!==pin)throw Error("Changed dependency "+file);};
requireHash("🛠️ShellHelpers/🔩️plumbing/🟦️.ts","2b0d6cbdaa2f0d5b306c6c82df15b4de6c0ce5c0daec76cb6a4840e1c6ff81a9");
requireHash("🔌️PluginRuntime/🧷️handle-contract/🟦️.ts","cb071ffc693177792733ec326eba32efb85adf0de69f30b9c358445636c2f82a");
requireHash("🏛️ShellHost/🪟️spawned-program/🟦️.ts","7792512a8b9d5e2006315dec59a1a0eab8372584e3698a927afc2815b3dbe51e");
requireHash("🏛️ShellHost/🚪️program-retirement/🟦️.ts","a582ca9a9b06370206dc6cbd903ff4c3190fa48538546caa59be476a9d1bb8a7");
const plumbing=await import(join(elements,"🛠️ShellHelpers/🔩️plumbing/🟦️.ts"));
const programs=await import(join(elements,"🏛️ShellHost/🪟️spawned-program/🟦️.ts"));
const retirement=await import(join(elements,"🏛️ShellHost/🚪️program-retirement/🟦️.ts"));

function proposal():string{
 let source=readFileSync(absolute,"utf8");if(hash(source)!==before||hash(report)!==reportPin)throw Error("Unreviewed source or report");
 const match=/^```diff\n([\s\S]*?)^```$/m.exec(report);if(!match)throw Error("Missing diff");
 const [from,to,...lines]=match[1]!.match(/[^\n]*\n/g)??[],logical=absolute.slice(root.length+1);
 if(from!==`--- current-live/${logical}\n`||to!==`+++ proposed/${logical}\n`)throw Error("Wrong path");
 for(let i=0;i<lines.length;){if(!lines[i++]!.startsWith("@@ "))throw Error("Bad hunk");let old="",next="";while(i<lines.length&&!lines[i]!.startsWith("@@ ")){const line=lines[i++]!,mark=line[0];if(![" ","+","-"].includes(mark!))throw Error("Bad row");if(mark!=="+")old+=line.slice(1);if(mark!=="-")next+=line.slice(1);}const at=source.indexOf(old);if(!old||at<0||source.lastIndexOf(old)!==at)throw Error("Ambiguous hunk");source=source.slice(0,at)+next+source.slice(at+old.length);}
 if(hash(source)!==after)throw Error("Unexpected proposed bytes");return source;
}

const source=proposal(),ast=ts.createSourceFile(absolute,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX),found=new Map<string,ts.VariableDeclaration[]>();
function visit(node:ts.Node){if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&["programShown","persistProgramDocument"].includes(node.name.text))found.set(node.name.text,[...found.get(node.name.text)??[],node]);ts.forEachChild(node,visit);}visit(ast);
function exactArrow(name:string):string{const nodes=found.get(name);if(nodes?.length!==1||!nodes[0]!.initializer||!ts.isArrowFunction(nodes[0]!.initializer))throw Error("Unexpected declaration "+name);return nodes[0]!.initializer.getText(ast);}
const code=`const programShown = ${exactArrow("programShown")}; const invoke = ${exactArrow("persistProgramDocument")}; return invoke;`;
const compiled=ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None},reportDiagnostics:true});
if(compiled.diagnostics?.length)throw Error("Extracted function syntax invalid");
const factory=new Function("core","parsePanelState","isViewOnlyV1","programContentAbandonedV1","programHistoryProjectionV1","programHistoryKeyV1","EMPTY_SHELL_HISTORY_PROJECTION_V1","shellHistoryProjectionAfterPatchV1","programRetirementKeepsDocumentV1","keepOrReattachProgramDocument","freeDocumentNameV1",compiled.outputText);

for(const row of vectors)test(row.name,async()=>{
 const controller=new AbortController();let started!:()=>void,settle!:(value:unknown)=>void,reject!:(reason:Error)=>void;
 const ready=new Promise<void>(resolve=>{started=resolve;}),history=new Promise((resolve,rejecter)=>{settle=resolve;reject=rejecter;});
 let reads=0,kept=0,drained=0;const app={id:"app"},session={pluginId:"plugin",instanceId:7,app,documentInitialized:false};
 const handle={readAppDocumentIdentity:async()=>({parent_document_id:"doc"}),readHistory:()=>{reads++;started();return history;}};
 const owner={handle,session,name:"app"},core={loadedPluginsRef:{current:[{handle}]},sessionRef:{current:session},openDocumentSessionsRef:{current:new Map()},historyStore:{get:()=>({})},localDataDir:"/@browser/os",localCatalogRef:{current:{documents:[]}},documentAttachmentLane:()=>({drain:async()=>{drained++;}})};
 const invoke=factory(core,()=>{throw Error("unexpected spawned panel");},()=>false,()=>false,programs.programHistoryProjectionV1,programs.programHistoryKeyV1,plumbing.EMPTY_SHELL_HISTORY_PROJECTION_V1,plumbing.shellHistoryProjectionAfterPatchV1,retirement.programRetirementKeepsDocumentV1,async()=>{kept++;},()=>{throw Error("unexpected rename");});
 const outcome=invoke(owner,{signal:controller.signal,progress:()=>{}}).then(()=>"done",()=>"refused");await ready;
 if(row.end==="abort")controller.abort(Error("cancelled"));if(row.end==="owner-changed")core.loadedPluginsRef.current=[];
 if(row.history==="failure")reject(Error("history unavailable"));else settle({cursor:1,upserts:row.history==="empty"?[]:[{seq:1,kind:"mutation",applied:row.history!=="unapplied"}]});
 const result=await outcome;expect(reads).toBe(row.reads);expect(result).toBe(row.expected==="refused"?"refused":"done");expect(kept).toBe(row.expected==="kept"?1:0);expect(drained).toBe(kept);
});
