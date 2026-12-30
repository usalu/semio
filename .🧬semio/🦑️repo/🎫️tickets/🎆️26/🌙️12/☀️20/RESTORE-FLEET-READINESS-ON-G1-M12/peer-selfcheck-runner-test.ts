import assert from "node:assert/strict";
import {mkdtemp,writeFile} from "node:fs/promises";
import {join} from "node:path";
import Ajv from "ajv";
import cases from "./peer-selfcheck-runner.cases.json" with {type:"json"};
import schema from "./peer-selfcheck-runner.schema.json" with {type:"json"};
import {scratchSelfCheck} from "./peer-selfcheck-runner-1354.ts";

assert(new Ajv({strict:false}).compile(schema)(cases));
const source="c".repeat(64),parent={binarySha256:"a".repeat(64),sourceCutSha256:"b".repeat(64),nativeSourceDigest:source},policies={roster:"1".repeat(64),workerObservation:"2".repeat(64),workerFleet:"3".repeat(64),workerSummary:"4".repeat(64),storeGate:"5".repeat(64)};
const report=JSON.stringify({version:1,ok:true,digest:source,modules:1,schemas:2,texts:3,error:null,nativeReadinessPolicy:{version:2,policies}});
const scripts={success:'printf "%s\\n" "$REPORT"',nonzero:'printf "%s\\n" "$REPORT"; exit 7',multiline:'printf "%s\\n%s\\n" "$REPORT" "$REPORT"',oversize:'while :; do printf "%s" "$REPORT"; done',"held-pipe":'sleep 10 & printf "%s\\n" "$REPORT"; exit 0'};
const results=[];
for(const test of cases){const start=Date.now(),out=await scratchSelfCheck(scripts[test.mode],report,parent,500),elapsed=Date.now()-start;assert.equal(out.status,test.status,test.name);assert(elapsed<3000,test.name);if(out.status==="accepted")assert.deepEqual((out.evidence as any).policies,policies);results.push({mode:test.mode,status:out.status,elapsed});}
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","peer-selfcheck-runner-"));await writeFile(join(root,"results.json"),JSON.stringify({results,synthetic:true}),{flag:"wx"});
console.log(JSON.stringify({cases:results.length,root,synthetic:true}));
