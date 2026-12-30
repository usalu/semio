/** 🧭 Independent JS twin and Ajv schema validation for the review fixture. */
const {readFileSync}=require("node:fs"),{join}=require("node:path"),Ajv=require("ajv"),assert=require("node:assert/strict");
const dir=__dirname,fixture=JSON.parse(readFileSync(join(dir,"custody-recovery-v1.cases.json"),"utf8"));
const schema=JSON.parse(readFileSync(join(dir,"custody-recovery-v1.schema.json"),"utf8"));
const ajv=new Ajv({strict:true});const valid=ajv.compile(schema);if(!valid(fixture))throw Error(JSON.stringify(valid.errors));
const input=ajv.compile(schema.properties.cases.items.properties.facts);
const scopes={"park-root":"root","park-path":"path","restore-no-replace":"path","record-restored":"path","record-cancel":"path","retain-continue":"none"};
function classify(f){
 let d;
 if(!input(f)||!f.rootPinned||f.intent!=="valid")d="park-root";
 else if(!f.ownerFenced||f.custody==="torn"||f.commit==="torn"||f.snapshot==="invalid"||f.displaced==="unsupported"||f.target==="unknown")d="park-path";
 else if(f.commit==="valid")d=f.custody==="valid"&&f.snapshot==="verified"&&f.displaced==="verified"&&f.target==="peer"?"retain-continue":"park-path";
 else if(f.custody==="valid"&&f.snapshot!=="verified")d="park-path";
 else if(f.displaced==="verified"&&f.target==="absent")d="restore-no-replace";
 else if(f.displaced==="verified"&&f.target==="retained")d="record-restored";
 else if(f.displaced==="absent"&&f.target==="original"&&f.unmovedProved&&f.custody==="missing")d="record-cancel";
 else d="park-path";
 return {decision:d,scope:scopes[d]};
}
for(const row of fixture.cases)assert.deepEqual(classify(row.facts),row.expected,row.id);
for(const bad of [null,{}, {...fixture.cases[0].facts,rootPinned:1}, {...fixture.cases[0].facts,target:"invalid"}])assert.deepEqual(classify(bad),{decision:"park-root",scope:"root"});
console.log(`JS/Ajv custody classifier: ${fixture.cases.length} fixture cases and 4 malformed observations passed`);
