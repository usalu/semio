const fs=require('node:fs'),path=require('node:path'),Ajv=require('ajv'),assert=require('node:assert/strict');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'peer-native-owner-wire-1333.schema.json'),'utf8'));
const check=new Ajv({strict:false}).compile({$ref:'#/definitions/Evidence',definitions:schema.definitions});
const keys=['roster','workerObservation','workerFleet','workerSummary','storeGate'],policies=Object.fromEntries(keys.map((k,i)=>[k,String(i+1).repeat(64)]));
const evidence={version:2,binarySha256:'a'.repeat(64),sourceCutSha256:'b'.repeat(64),nativeSourceDigest:'c'.repeat(64),policies};assert(check(evidence));
for(const key of keys){let copy=structuredClone(evidence);delete copy.policies[key];assert(!check(copy));}assert(!check({...evidence,version:1}));assert(!check({...evidence,policies:{...policies,extra:'a'.repeat(64)}}));
const patch=fs.readFileSync(path.join(__dirname,'🗑️generated/peer-native-producer-composed-1347.patch'),'utf8');for(const key of keys)assert(patch.includes('"'+key+'"'));assert(patch.includes('serde_json::json!({"version":2,"policies":'));
console.log(JSON.stringify({fiveOwnerWire:true,missingOwners:5,oldVersionRejected:true,extraRejected:true,rustExecuted:false}));
