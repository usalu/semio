/** 🧾 Authenticates every completed top-level R372 regression slice. */
import assert from "node:assert/strict";
import {basename,relative} from "node:path";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {r372BrowserFiles,r372BrowserSlices,r372Normal,r372Auth,r372Pin} from "./ifc-r372-browser-sweep.ts";

/** 🔍 Refuses incomplete, skipped, altered or non-R372 top-level receipts. */
export function parseR372SweepEvidence(record:{command?:string;state?:string;exitCode?:number},text:string,registry:string){
 assert.equal(record.state,"finished");assert.equal(record.exitCode,0);
 assert.ok(typeof record.command==="string"&&record.command.includes("ifc-r372-browser-sweep")&&record.command.includes("--run"),"Expected direct top-level R372 sweep receipt");
 const lines=text.split("\n"),final=lines.findLast(row=>row.startsWith('{"candidate":'));assert.ok(final);
 assert.deepEqual(JSON.parse(final),{candidate:r372Normal,manifestSha256:r372Pin,caseManifest:registry,outcomes:Array(r372BrowserSlices.length).fill(0)});
 const slices=text.split(/(?=^bun test v)/mu).filter(part=>part.startsWith("bun test v"));
 assert.equal(slices.length,r372BrowserSlices.length);
 const total={files:0,cases:0,assertions:0};
 for(const [index,part] of slices.entries()){
  const files=r372BrowserSlices[index]!,site=index===15||index===16||index===18||index===21?r372Auth:r372Normal;
  const marker=part.split("\n").find(row=>row.startsWith('{"slice":"'+index+'/24"'));assert.ok(marker);
  assert.deepEqual(JSON.parse(marker),{slice:index+"/24",candidate:site,manifestSha256:r372Pin,caseManifest:registry,cases:files.map(file=>basename(file)),exit:0});
  const result=parseFileEvidence(part,files.map(file=>relative(process.cwd(),file)+":"));
  assert.equal(result.fail,0);total.files+=files.length;total.cases+=result.pass;total.assertions+=result.assertions;
 }
 assert.equal(total.files,r372BrowserFiles.length);return total;
}
