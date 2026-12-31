/** 🧾 Parses complete Bun file results without crediting skips or unaccounted failures. */
import assert from "node:assert/strict";

type Outcome={pass:number;fail:number;names:string[];failures:string[]};
/** 🔍 Verifies the exact file headings, individual results and terminal accounting. */
export function parseFileEvidence(output:string,headings:readonly string[],failureFile?:string){
 assert.match(output,/^bun test v[^\r\n]+$/mu);assert.equal([...output.matchAll(/^bun test v[^\r\n]+$/gmu)].length,1);
 assert.doesNotMatch(output,/^\s*(?:\((?:skip|todo|error)\)|[1-9]\d*\s+(?:skips?|skipped|todos?|errors?)\b|# Unhandled error|error:)/imu);
 const lines=output.split(/\r?\n/u),files=new Map<string,Outcome>();let current:string|undefined,summary=false,declaredFailures=0;const failureSummary:string[]=[];
 for(const line of lines){
  const failureHeader=/^(\d+) tests? failed:$/u.exec(line);if(failureHeader){assert.ok(!summary);summary=true;declaredFailures=Number(failureHeader[1]);current=undefined;continue}
  if(/\.test\.ts:$/u.test(line)){assert.ok(!summary&&headings.includes(line)&&!files.has(line),"Unexpected or duplicate file heading: "+line);current=line;files.set(line,{pass:0,fail:0,names:[],failures:[]});continue}
  const event=/^\((pass|fail|skip|todo|error)\) (.+?) \[[^\]\r\n]+\]$/u.exec(line)??/^\((pass)\) (\S(?:.*\S)?)$/u.exec(line);
  if(event){assert.ok(event[1]==="pass"||event[1]==="fail");if(summary){assert.equal(event[1],"fail");failureSummary.push(event[2]);continue}assert.ok(current,"Result outside a file");const file=files.get(current)!;assert.ok(!file.names.includes(event[2]),"Duplicate test result");file.names.push(event[2]);if(event[1]==="pass")file.pass++;else{file.fail++;file.failures.push(event[2])}continue}
  assert.doesNotMatch(line,/^\((?:pass|fail|skip|todo|error)\)/u,"Unrecognized test result");
 }
 assert.deepEqual([...files.keys()],headings,"File headings differ from the exact selected slice");
 const count=(pattern:RegExp)=>{const matches=[...output.matchAll(pattern)];assert.equal(matches.length,1,"Missing or duplicate terminal count");return Number(matches[0][1])};
 const pass=count(/^\s*(\d+) pass\s*$/gmu),fail=count(/^\s*(\d+) fail\s*$/gmu),assertions=count(/^\s*(\d+) expect\(\) calls\s*$/gmu);
 const ran=[...output.matchAll(/^Ran (\d+) tests? across (\d+) files?\.[^\r\n]*$/gmu)];assert.equal(ran.length,1);assert.equal(Number(ran[0][2]),headings.length);
 let observedPass=0,observedFail=0;for(const [heading,result] of files){assert.ok(result.pass+result.fail>0,"File has no accounted results");if(result.fail)assert.equal(heading,failureFile,"Failure in unchanged file");observedPass+=result.pass;observedFail+=result.fail}
 assert.equal(pass,observedPass);assert.equal(fail,observedFail);assert.equal(Number(ran[0][1]),pass+fail);assert.ok(assertions>0);
 if(fail){assert.ok(summary);const failed=files.get(failureFile!)!;assert.equal(declaredFailures,fail);assert.equal(failureSummary.length,fail);assert.deepEqual(failureSummary,failed.failures);}else assert.ok(!summary&&failureSummary.length===0);
 return {pass,fail,assertions,files};
}
