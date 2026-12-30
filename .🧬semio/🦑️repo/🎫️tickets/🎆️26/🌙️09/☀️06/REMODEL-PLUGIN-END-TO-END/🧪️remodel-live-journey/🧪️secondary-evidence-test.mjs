import assert from "node:assert/strict";
import { secondaryFailureEvidence } from "./📜️secondary-evidence.mjs";
const records = [{kind:"error",text:"fresh actor fault",at:1}];
const result = await secondaryFailureEvidence({console:records,text:async()=>"Plugin Recovery"});
records.push({kind:"error",text:"later"});
assert.deepEqual(result,{console:[{kind:"error",text:"fresh actor fault",at:1}],text:"Plugin Recovery"});
assert.deepEqual(await secondaryFailureEvidence({console:[],text:async()=>{throw Error("closed")}}),{console:[],text:null});
