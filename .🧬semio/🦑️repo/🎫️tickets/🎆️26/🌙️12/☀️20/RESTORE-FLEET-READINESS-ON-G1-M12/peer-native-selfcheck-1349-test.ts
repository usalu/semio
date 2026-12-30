import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import cases from "./peer-native-selfcheck-1349.cases.json" with {type:"json"};
import {assemblePeerNativeEvidence} from "./peer-native-selfcheck-1349.ts";
const schema=JSON.parse(await readFile(new URL("./🗑️generated/peer-native-selfcheck-schema-1348.json",import.meta.url),"utf8"));
const ajv=new Ajv({strict:false});
const native=ajv.compile({$ref:"#/definitions/PeerNativeSelfCheck",definitions:schema.definitions});
const generic=ajv.compile({$ref:"#/definitions/SelfCheck",definitions:schema.definitions});
const parent={binarySha256:"a".repeat(64),sourceCutSha256:"b".repeat(64),nativeSourceDigest:"c".repeat(64)};
const policies={roster:"d".repeat(64),workerObservation:"e".repeat(64),workerFleet:"f".repeat(64),workerSummary:"0".repeat(64),storeGate:"1".repeat(64)};
const report={version:1,ok:true,digest:parent.nativeSourceDigest,modules:1,schemas:2,texts:3,error:null};
assert(generic(report));
assert(!native(report));
assert(!assemblePeerNativeEvidence(JSON.stringify(report),0,parent));
for(const [mode,valid,accepted] of cases){
 const row:any={...report,nativeReadinessPolicy:{version:2,policies:{...policies}}};
 const current={...parent};
 if(mode==="missing")delete row.nativeReadinessPolicy;
 if(mode==="old-version")row.nativeReadinessPolicy.version=1;
 if(mode==="missing-store")delete row.nativeReadinessPolicy.policies.storeGate;
 if(mode==="unexpected-owner")row.nativeReadinessPolicy.policies.unknown="2".repeat(64);
 if(mode==="child-cut")row.sourceCutSha256=parent.sourceCutSha256;
 if(mode==="valid-failure"||mode==="failure-evidence"){row.ok=false;row.error="unready";}
 if(mode==="valid-failure")delete row.nativeReadinessPolicy;
 if(mode==="wrong-native-source")current.nativeSourceDigest="3".repeat(64);
 if(mode==="parent-binary")current.binarySha256="invalid";
 if(mode==="missing-success-digest")row.digest=null;
 let stdout=JSON.stringify(row);
 if(mode==="duplicate")stdout=stdout.replace('"ok":true,','"ok":false,"ok":true,');
 assert.equal(native(JSON.parse(stdout)),valid,mode);
 const evidence=assemblePeerNativeEvidence(stdout+"\n",mode==="exit"?1:0,current);
 assert.equal(!!evidence,accepted,mode);
 if(evidence){assert.deepEqual(evidence,{version:2,...parent,policies});assert(Object.isFrozen(evidence.policies));}
}
console.log(JSON.stringify({scenarios:cases.length,ajv:true,genericUnchanged:true}));
