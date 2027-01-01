/** 🧾 Reads exact per-file results from the managed R373 release suite. */
import assert from "node:assert/strict";
import {basename,relative,resolve} from "node:path";
import {r372BrowserSlices} from "./ifc-r372-browser-sweep.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";

const root=import.meta.dirname;
export const r373Registry="322d8ee79cc4cecab70e5fb9c4eb28dcb0ca6a1c7a0bbe723d6d1008e342cfd3";
export const r373Plan="7ac5325b0883d96d129c37ec11e622196b44a673492f73ce2018eb2e7fd82d44";
export const r373Pin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
export const r373Normal=resolve(root,"🗑️generated/repeat-portable-a");
export const r373Auth=resolve(root,"🗑️generated/repeat-portable-auth");
const corrections=[
 {index:16,file:resolve(root,"ifc-r373-signed-browser.test.ts"),label:"signed texture coordinates repeat on both sides of zero in type and placed IFC previews"},
 {index:21,file:resolve(root,"ifc-r373-quarter-turn-browser.test.ts"),label:"explicit authored quarter turns map pixels and preserve native IFC in both preview paths"},
];
const browser=resolve(root,"ifc-mixed-editor-browser.test.ts");
const units=["ifc-cpu-face-pass.test.ts","ifc-cpu-texture-oracle.test.ts","ifc-mixed-gpu-face-plan.test.ts","ifc-r373-portable.test.ts"].map(name=>resolve(root,name));
type Slice={files:string[];site:string;engine?:string};
const expected:Slice[]=[
 ...r372BrowserSlices.map((files,i)=>({files,site:[15,16,18,21].includes(i)?r373Auth:r373Normal})),
 {files:units,site:r373Normal},
 ...["chromium","webkit","webkit-software"].map(engine=>({files:[browser],site:r373Auth,engine})),
];
type Run=Readonly<{command:string;state:string;exitCode?:number}>;
type Corrected=Readonly<{record:Run;output:string}>;
const indices=expected.map((_,i)=>i);
const prefix='{"slice":';
const countFiles=(files:string[])=>files.map(file=>relative(process.cwd(),file)+":");
const lines=(text:string)=>text.split(/\r?\n/u);
const markers=(text:string)=>lines(text).filter(line=>line.startsWith(prefix)).map(line=>JSON.parse(line));
const segments=(text:string)=>text.split(/(?=^bun test v)/mu).filter(part=>part.startsWith("bun test v"));
function checkMarker(index:number,marker:object,exit:number){
 const {files,site,engine}=expected[index]!;
 const identity={slice:index+"/"+expected.length,candidate:site,manifestSha256:r373Pin,registry:r373Registry,cases:files.map(file=>basename(file)),engine,exit};
 assert.deepEqual(marker,JSON.parse(JSON.stringify(identity)));
}

/** 🔎 Counts only completed and individually passing slices during an active run. */
export function parseR373PassingSlices(text:string){
 const grouped=segments(text),result=[];
 for(const [index,marker] of markers(text).entries()){
  checkMarker(index,marker,marker.exit);
  if(marker.exit===0){
   const evidence=parseFileEvidence(grouped[index]!,countFiles(expected[index]!.files));
   assert.equal(evidence.fail,0);
   result.push({index,files:expected[index]!.files.length,cases:evidence.pass,assertions:evidence.assertions});
  }
 }
 return result;
}

/** 🔏 Requires all expected records and permits only explicitly requalified pixel assertions. */
export function parseR373ReleaseEvidence(record:Run,text:string,fixed?:Corrected){
 assert.ok(record.command.includes("ifc-r373-browser"));
 assert.ok(record.state==="finished"||record.state==="failed","The R373 suite has no terminal receipt");
 const final=lines(text).findLast(line=>line.startsWith('{"mode":"--run"'));
 assert.ok(final,"The managed run has no complete qualification summary");
 const {outcomes}=JSON.parse(final) as {outcomes:number[]};
 assert.equal(outcomes.length,expected.length);
 assert.ok(outcomes.every((exit,i)=>exit===0||exit===1&&corrections.some(row=>row.index===i)));
 const failed=outcomes.some(Boolean);
 assert.equal(record.state,failed?"failed":"finished");
 assert.equal(record.exitCode,Number(failed));
 assert.deepEqual(JSON.parse(final),{mode:"--run",candidate:r373Normal,manifestSha256:r373Pin,registry:r373Registry,indices,outcomes});
 const all=markers(text),grouped=segments(text);
 assert.equal(all.length,expected.length);assert.equal(grouped.length,expected.length);
 const passed=parseR373PassingSlices(text);
 if(failed){
  assert.ok(fixed,"Pixel correction evidence is required");
  assert.equal(fixed.record.state,"finished");assert.equal(fixed.record.exitCode,0);
  assert.ok(fixed.record.command.includes("ifc-r373-receipt-correction"));
  const modern=segments(fixed.output);
  const receipts=lines(fixed.output).filter(line=>line.startsWith('{"correction":')).map(line=>JSON.parse(line));
  assert.equal(modern.length,corrections.length);
  assert.deepEqual(receipts,corrections.map(({file,index})=>({correction:basename(file),slice:index,pin:r373Pin,registry:r373Registry})));
  for(const [order,{index,file,label}] of corrections.entries()){
   const replacement=parseFileEvidence(modern[order]!,countFiles([file]));
   assert.equal(replacement.pass,1);assert.equal(replacement.fail,0);
   if(outcomes[index]===0)continue;
   const old=grouped[index]!;
   assert.ok(lines(old).some(line=>line.startsWith("(fail) "+label+" [")));
   assert.deepEqual(lines(old).filter(line=>line.endsWith(".test.ts:")),countFiles(expected[index]!.files));
   assert.deepEqual(lines(old).filter(line=>/^\((?:pass|fail|skip|todo|error)\)/u.test(line)).map(line=>line.replace(/ \[[^\]]+\]$/u,"")),["(fail) "+label]);
   assert.deepEqual(lines(old).filter(line=>/^(?:error:|# Unhandled error)/u.test(line)),["error: expect(received).toEqual(expected)"]);
   for(const count of [/^\s*0 pass\s*$/gmu,/^\s*1 fail\s*$/gmu,/^Ran 1 test across 1 file\./gmu])
    assert.equal([...old.matchAll(count)].length,1);
   passed.push({index,files:1,cases:replacement.pass,assertions:replacement.assertions});
  }
 }else assert.equal(fixed,undefined);
 assert.equal(passed.length,expected.length);
 const totals=passed.reduce((sum,row)=>({files:sum.files+row.files,cases:sum.cases+row.cases,assertions:sum.assertions+row.assertions}),{files:0,cases:0,assertions:0});
 assert.equal(totals.files,421);
 return {uniqueFiles:419,...totals};
}
