import assert from "node:assert/strict";
import { mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync } from "node:fs";
import { basename,join } from "node:path";
import { fileURLToPath } from "node:url";
import { landChangesetV1,landStageReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const ticket=fileURLToPath(new URL(".",import.meta.url));
const generated=join(ticket,"🗑️generated"), id="ime";
const [planPin,reviewPin,extra]=process.argv.slice(2);
const digest=/^[a-f0-9]{64}$/u, sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
assert.ok(!extra&&digest.test(planPin??"")&&digest.test(reviewPin??""),"Provide the exact audited plan and IME review hashes");
const planBytes=readFileSync(join(generated,"overlay-batch-plan.json"));
const reviewBytes=readFileSync(join(ticket,"am-ime-combination.json"));
assert.equal(sha(planBytes),planPin,"Release plan changed");
assert.equal(sha(reviewBytes),reviewPin,"IME review changed");
const plan=JSON.parse(planBytes.toString("utf8"));
const review=JSON.parse(reviewBytes.toString("utf8"));
assert.equal(review.schema,"semio.bim.am-ime-combination/v1");
const { path,heldBaseSha256,stagedSha256,mergedSha256,stagedPatch }=review;
assert.equal(stagedPatch.path,basename(stagedPatch.path));
const patch=readFileSync(join(ticket,stagedPatch.path));
assert.equal(sha(patch),stagedPatch.sha256,"Staged IME patch changed");
const part=plan.stages.findIndex((rows:{path:string;before:string;after:string}[])=>rows.some(row=>row.path===path&&row.before===heldBaseSha256&&row.after===stagedSha256));
assert.ok(part>=0,"Staged IME preimage is not in the exact audited plan");
const source=landChangesetV1(join(generated,"am",String(part+1).padStart(2,"0")));
const input=source.bytes.get(path);
assert.ok(input&&sha(input)===stagedSha256,"Staged IME input changed");

const [header,from,to,hunk,...lines]=patch.toString("utf8").match(/[^\n]*\n/g)??[];
assert.equal(header,"diff --git a/"+path+" b/"+path+"\n");
assert.equal(from,"--- a/"+path+"\n");
assert.equal(to,"+++ b/"+path+"\n");
assert.match(hunk??"",/^@@ -\d+,\d+ \+\d+,\d+ @@\n$/u);
assert.ok(lines.length&&lines.every(line=>/^[ +\-]/u.test(line)),"Unexpected IME patch rows");
const old=lines.filter(line=>line[0]!=="+").map(line=>line.slice(1)).join("");
const next=lines.filter(line=>line[0]!=="-").map(line=>line.slice(1)).join("");
const text=new TextDecoder("utf-8",{fatal:true}).decode(input);
const offset=text.indexOf(old);
assert.ok(old&&offset>=0&&text.lastIndexOf(old)===offset,"Staged IME patch context changed");
const merged=new TextEncoder().encode(text.slice(0,offset)+next+text.slice(offset+old.length));
assert.equal(sha(merged),mergedSha256,"Merged IME result differs from the review");

const temporary=mkdtempSync(join(generated,"ime-"));
const directory=join(generated,id);
try {
  mkdirSync(join(temporary,"objects"));
  writeFileSync(join(temporary,"objects",mergedSha256),merged,{flag:"wx"});
  writeFileSync(join(temporary,"stage.json"),JSON.stringify({ version:1,id,lane:"agent",title:"Preserve IME composition during BIM draft input",bases:{[path]:stagedSha256},objects:{[path]:mergedSha256},deletes:[] })+"\n",{flag:"wx"});
  const stage=landChangesetV1(temporary);
  assert.deepEqual(stage.entries.map(entry=>[entry.path,entry.base,entry.after]),[[path,stagedSha256,mergedSha256]]);
  renameSync(temporary,directory);
  console.log(JSON.stringify({directory,receipt:landStageReceiptV1(stage),stagePin:sha(readFileSync(join(directory,"stage.json"))),path,planPin,reviewPin}));
} finally { rmSync(temporary,{recursive:true,force:true}); }
