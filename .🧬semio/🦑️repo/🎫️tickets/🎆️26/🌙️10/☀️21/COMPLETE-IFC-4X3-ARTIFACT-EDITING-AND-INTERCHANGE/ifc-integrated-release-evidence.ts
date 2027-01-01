/** 🧾 Verifies a complete managed qualification for the integrated editor. */
import assert from "node:assert/strict";
import {basename,relative,resolve,sep} from "node:path";
import {r372BrowserSlices} from "./ifc-r372-browser-sweep.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";

const root=import.meta.dirname;
export const integratedPin="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
export const integratedPlan="8631985ebc175d550f3ea342ca2aa49370d703499e124626d8340f1168b30623";
export const integratedCandidate=resolve(root,"🗑️generated/integrated-auth");
export const integratedNormal=resolve(root,"🗑️generated/rebased-a");
const file=(name:string)=>resolve(root,name);
const replacements=new Map([
 [16,file("ifc-r373-signed-browser.test.ts")],
 [21,file("ifc-r373-quarter-turn-browser.test.ts")],
]);
const inherited=file("ifc-integrated-corpus-test-binding.ts"),integrated=file("ifc-integrated-preview-test-binding.ts");
type Slice={files:string[];candidate:string;preloads:string[];engine?:string};
export const integratedEvidenceSlices:Slice[]=[
 ...r372BrowserSlices.map((files,i):Slice=>{
  const replacement=replacements.get(i);
  return {files:replacement?[replacement]:files,candidate:[15,16,18,21].includes(i)?integratedCandidate:integratedNormal,preloads:replacement?[integrated]:[inherited]};
 }),
 {files:["ifc-cpu-face-pass.test.ts","ifc-cpu-texture-oracle.test.ts","ifc-mixed-gpu-face-plan.test.ts",
  "ifc-r378-integrated-preview.test.ts","ifc-certified-type-solid.test.ts","ifc-authored-box-mapped.test.ts",
  "ifc-one-sided-texture-native.test.ts"].map(file),candidate:integratedNormal,preloads:[]},
 {files:["ifc-one-sided-texture-browser.test.ts","ifc-authored-solid-app-browser.test.ts","ifc-certified-type-app-browser.test.ts"].map(file),candidate:integratedCandidate,preloads:[integrated]},
 ...["chromium","webkit","webkit-software"].map(engine=>({files:[file("ifc-mixed-editor-browser.test.ts")],candidate:integratedCandidate,preloads:[integrated],engine})),
];
const uniqueFiles=new Set(integratedEvidenceSlices.flatMap(row=>row.files)).size;
const headings=(files:string[])=>files.map(path=>relative(process.cwd(),path).split(sep).join("/") + ":");
const complete=(lines:string[],from:number,to:number,files:string[])=>parseFileEvidence(lines.slice(from,to).join("\n"),headings(files));

/** 🔒 Accepts a finished managed run with the pinned package, every expected file and exact accounting. */
export function parseIntegratedReleaseEvidence(record:{command:string;state:string;exitCode?:number},log:string,registry:string){
 assert.equal(record.state,"finished");
 assert.equal(record.exitCode,0);
 assert.ok(record.command.includes("ifc-integrated-sweep --run"));
 assert.match(registry,/^[0-9a-f]{64}$/u);
 const lines=log.split(/\r?\n/u),markers=lines.flatMap((line,index)=>line.startsWith('{"slice":')?[index]:[]);
 assert.equal(markers.length,integratedEvidenceSlices.length);
 const outcomes=[];
 for(const [index,slice] of integratedEvidenceSlices.entries()){
  const marker=markers[index]!;
  const evidence=complete(lines,index===0?0:markers[index-1]!+1,marker,slice.files);
  assert.equal(evidence.fail,0);
  const result={index,exit:0,cases:evidence.pass,assertions:evidence.assertions};
  assert.deepEqual(JSON.parse(lines[marker]!),{
   slice:index+"/"+integratedEvidenceSlices.length,candidate:slice.candidate,registry,manifestSha256:integratedPin,
   files:slice.files.map(path=>basename(path)),...(slice.engine?{engine:slice.engine}:{}),...result,
  });
  outcomes.push(result);
 }
 const terminalIndices=lines.flatMap((line,index)=>line.startsWith('{"mode":')?[index]:[]);
 assert.equal(terminalIndices.length,1);
 const end=terminalIndices[0]!;
 assert.ok(end>markers.at(-1)!);
 assert.doesNotMatch(lines.slice(markers.at(-1)!+1).join("\n"),/^bun test v/mu);
 assert.deepEqual(JSON.parse(lines[end]!),{mode:"--run",registry,manifestSha256:integratedPin,plan:integratedPlan,uniqueFiles,outcomes});
 return {uniqueFiles,files:integratedEvidenceSlices.reduce((sum,row)=>sum+row.files.length,0),
  cases:outcomes.reduce((sum,row)=>sum+row.cases,0),assertions:outcomes.reduce((sum,row)=>sum+row.assertions,0)};
}
