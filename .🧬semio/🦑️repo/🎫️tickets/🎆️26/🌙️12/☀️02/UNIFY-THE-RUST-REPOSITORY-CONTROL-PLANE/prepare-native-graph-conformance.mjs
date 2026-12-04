/** 🧬️ Publishes real retained conformance receipts into a private test directory. */
import assert from "node:assert/strict";
import {lstatSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {pathToFileURL} from "node:url";

const [root,records]=process.argv.slice(2);
assert(lstatSync(records).isDirectory());
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const stamps=join(library,"🏗️build/🕸️graph/📥️inference/🔖️stamps");
const directory=join(stamps,"🧮️conformance");
const {CONFORMANCE_CORPUS_V1,CONFORMANCE_SOURCE_POLICY_V1,resolveStampV1}=await import(pathToFileURL(join(directory,"🟨️.mjs")));
const {RUNNERS_V1}=await import(pathToFileURL(join(directory,"🏃️runners/🟨️.mjs")));
const protocol=JSON.parse(readFileSync(join(stamps,"🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const;
const codeFiles=CONFORMANCE_SOURCE_POLICY_V1.receiptInputs.map(name=>relative(library,join(directory,name)));
const observed=[];
for(const id of protocol.derived){
 const result=await resolveStampV1({id,declared:protocol.inferrers[id].stamp,root:library,directory:records,
  runners:RUNNERS_V1,provider:CONFORMANCE_CORPUS_V1.providers[id],codeFiles});
 assert(result.stamp,result.reason);
 observed.push({id,key:result.key,stamp:result.stamp});
}
console.log(JSON.stringify({version:1,directory:records,stamps:observed}));
