/** ⚖️ Reads a complete exact-package R387 regression receipt. */
import assert from "node:assert/strict";
import {basename} from "node:path";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {r387Files,r387Heading,r387Pin,r387Plan,r387Slices} from "./ifc-r387-browser-sweep.ts";

type Record={state:string;exitCode?:number;command:string};

/** 🧾 Credits only complete passing native and browser slices on the pinned candidate. */
export function parseR387Evidence(record:Record,log:string,registry:string){
 assert.equal(record.state,"finished");
 assert.equal(record.exitCode,0);
 assert.ok(record.command.includes("ifc-r387-browser-sweep --run"));
 assert.match(registry,/^[a-f0-9]{64}$/u);
 const lines=log.split(/\r?\n/u),markers=lines.flatMap((line,index)=>line.startsWith('{"slice":')?[index]:[]);
 assert.equal(markers.length,r387Slices.length);
 const outcomes=r387Slices.map((slice,index)=>{
  const at=markers[index]!,start=index===0?0:markers[index-1]!+1;
  const result=parseFileEvidence(lines.slice(start,at).join("\n"),slice.files.map(r387Heading));
  assert.equal(result.fail,0);
  const proof={index,exit:0,cases:result.pass,assertions:result.assertions};
  assert.deepEqual(JSON.parse(lines[at]!),{slice:slice.name,registry,manifestSha256:r387Pin,files:slice.files.map(path=>basename(path)),...proof});
  return proof;
 });
 const ending=lines.slice(markers.at(-1)!+1);
 assert.doesNotMatch(ending.join("\n"),/^bun test v/mu);
 const terminal=ending.filter(line=>line.startsWith('{"mode":'));
 assert.equal(terminal.length,1);
 assert.deepEqual(JSON.parse(terminal[0]!),{mode:"--run",registry,manifestSha256:r387Pin,plan:r387Plan,uniqueFiles:r387Files,outcomes});
 return {uniqueFiles:r387Files,files:r387Slices.reduce((sum,row)=>sum+row.files.length,0),
  cases:outcomes.reduce((sum,row)=>sum+row.cases,0),assertions:outcomes.reduce((sum,row)=>sum+row.assertions,0)};
}
