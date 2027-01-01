/** ⚖️ Combines exact inherited qualification with complete corrected browser slices. */
import assert from "node:assert/strict";
import {basename} from "node:path";
import {integratedEvidenceSlices,integratedPin,integratedPlan,parseIntegratedReleaseEvidence} from "./ifc-integrated-release-evidence.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {correctionSlices,correctedFiles,correctionHeadings,correctionSource} from "./ifc-r379-texture-slice.ts";

type Run={command:string;state:string;exitCode?:number};
const assertion='error: expect(received).toContain(expected)';
const message='Expected to contain: "Texture transform unsupported"\nReceived: "Type geometry · #43 · 2 diagnostics · Pixel texture · Stored colors · Solid verification omitted"';
const timeout="TimeoutError: waitForFunction: Timeout 15000ms exceeded.";
const uniqueFiles=new Set(integratedEvidenceSlices.flatMap(row=>row.files)).size;
const lines=(text:string)=>text.split(/\r?\n/u);
const markers=(values:string[],prefix:string)=>values.flatMap((line,index)=>line.startsWith(prefix)?[index]:[]);

function verifyExpectedFailure(block:string[],heading:string,index:number,stale:string){
 const headingIndex=block.indexOf(heading);
 assert.ok(headingIndex>=0);
 const next=block.findIndex((line,i)=>i>headingIndex&&(/\.test\.ts:$/u.test(line)||/^\d+ tests? failed:$/u.test(line)));
 const own=block.slice(headingIndex,next<0?undefined:next).join("\n");
 if(index===25){
  assert.ok(own.includes(timeout));
  assert.ok(own.includes("ifc-authored-solid-app-browser.test.ts:13:13)"));
  assert.ok(own.includes("ifc-authored-solid-app-browser.test.ts:58:10"));
  assert.equal(block.filter(line=>line===timeout).length,1);
 }else{
  assert.ok(own.includes(assertion+"\n\n"+message));
  assert.equal(block.filter(line=>line===assertion).length,1);
 }
 const clean=index===25?[...block]:block.filter(line=>line!==assertion);
 if(!clean.some(line=>/^\d+ tests? failed:$/u.test(line))){
  const failure=clean.filter(line=>line.startsWith("(fail) "+stale+" ["));
  assert.equal(failure.length,1);
  clean.push("1 test failed:",failure[0]!);
 }
 return clean.join("\n");
}

/** 🎯 Requires the three observed historic failures and replaces their complete slices. */
export async function parseCorrectedReleaseEvidence(record:Run,raw:string,registry:string,correction:Run,correctedRaw:string){
 assert.equal(record.state,"failed");
 assert.equal(record.exitCode,1);
 assert.ok(record.command.includes("ifc-integrated-sweep --run"));
 assert.equal(correction.state,"finished");
 assert.equal(correction.exitCode,0);
 const source=await correctionSource();
 assert.ok(correction.command.includes("ifc-r379-texture-slice "+source));
 const original=lines(raw),cuts=markers(original,'{"slice":'),end=markers(original,'{"mode":');
 assert.equal(cuts.length,integratedEvidenceSlices.length);
 assert.equal(end.length,1);
 assert.ok(end[0]!>cuts.at(-1)!);
 const terminal=JSON.parse(original[end[0]!]!);
 assert.equal(terminal.outcomes.length,integratedEvidenceSlices.length);
 assert.deepEqual(terminal,{mode:"--run",registry,manifestSha256:integratedPin,plan:integratedPlan,uniqueFiles,outcomes:terminal.outcomes});
 const next=lines(correctedRaw),nextCuts=markers(next,'{"correction":');
 assert.equal(nextCuts.length,correctionSlices.length);
 assert.doesNotMatch(next.slice(nextCuts.at(-1)!+1).join("\n"),/^bun test v/mu);
 const normalized=new Map<number,{body:string[];row:string}>();
 for(const [proof,entry] of correctionSlices.entries()){
  const {index,old,updated,stale,replacement}=entry,slice=integratedEvidenceSlices[index]!;
  const headings=correctionHeadings(slice.files),oldHeading=headings.find(line=>line.endsWith("/"+old+":"))!;
  const nextFiles=correctedFiles(entry),nextHeadings=correctionHeadings(nextFiles),nextHeading=nextHeadings.find(line=>line.endsWith("/"+updated+":"))!;
  const start=index===0?0:cuts[index-1]!+1,marker=cuts[index]!;
  const firstLog=original.slice(start,marker),lastSlice={index,exit:1,cases:0,assertions:0};
  const failed=parseFileEvidence(verifyExpectedFailure(firstLog,oldHeading,index,stale),headings,oldHeading);
  assert.equal(failed.fail,1);
  assert.deepEqual(failed.files.get(oldHeading)?.failures,[stale]);
  const row=JSON.parse(original[marker]!);
  assert.deepEqual(row,{
   slice:index+"/"+integratedEvidenceSlices.length,candidate:slice.candidate,registry,manifestSha256:integratedPin,
   files:slice.files.map(path=>basename(path)),...lastSlice,
  });
  assert.deepEqual(terminal.outcomes[index],lastSlice);
  const nextIndex=nextCuts[proof]!,nextLog=next.slice(proof===0?0:nextCuts[proof-1]!+1,nextIndex);
  const corrected=parseFileEvidence(nextLog.join("\n"),nextHeadings);
  assert.equal(corrected.fail,0);
  assert.deepEqual(corrected.files.get(nextHeading)?.names,[replacement]);
  assert.equal(corrected.pass,failed.pass+1);
  for(const heading of headings.filter(name=>name!==oldHeading))
   assert.deepEqual(corrected.files.get(heading),failed.files.get(heading));
  assert.deepEqual(JSON.parse(next[nextIndex]!),{correction:"r379-texture-slice",index,registry,manifest:integratedPin,source,
   files:nextFiles.map(path=>basename(path)),cases:corrected.pass,assertions:corrected.assertions});
  const result={index,exit:0,cases:corrected.pass,assertions:corrected.assertions};
  terminal.outcomes[index]=result;
  normalized.set(index,{body:nextLog.map(line=>line===nextHeading?oldHeading:line),row:JSON.stringify({...row,...result})});
 }
 original[end[0]!]=JSON.stringify(terminal);
 const log=cuts.flatMap((marker,index)=>{
  const replacement=normalized.get(index);
  return replacement?[...replacement.body,replacement.row]:original.slice(index===0?0:cuts[index-1]!+1,marker+1);
 }).concat(original.slice(cuts.at(-1)!+1)).join("\n");
 return parseIntegratedReleaseEvidence({...record,state:"finished",exitCode:0},log,registry);
}
