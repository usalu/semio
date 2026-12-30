/** 🧪 Cross-check neutral checkpoint cases without signing or issuing a receipt. */
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import Ajv from 'ajv';
const {validateJsonSchemaSubset}=await import(join(process.cwd(),'🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts'));

const schema=JSON.parse(readFileSync(join(import.meta.dir,'recovery-checkpoint.schema.json'),'utf8'));
const fixture=JSON.parse(readFileSync(join(import.meta.dir,'recovery-checkpoint-cases.json'),'utf8'));
const ajv=new Ajv({allErrors:true,strict:false}).compile(schema);
function semantics(document:any,expected:any):boolean{
 if(!['group','authority','origin','ownerGeneration','rosterEpoch','policyDigest','nonce'].every(key=>document[key]===expected[key]))return false;
 if(document.issuedAtMs>expected.nowMs||document.expiresAtMs<=expected.nowMs||document.expiresAtMs<=document.issuedAtMs||expected.usedNonces.includes(document.nonce))return false;
 const names=Object.keys(document.heads).sort(),roster=[...expected.roster].sort();
 if(new Set(roster).size!==roster.length||!roster.includes(document.origin)||JSON.stringify(names)!==JSON.stringify(roster))return false;
 return names.every(name=>{const head=document.heads[name];return head.kind==='empty'||head.hlc.slice(21)===name&&head.events<=head.bytes;});
}
for(const row of fixture.cases){
 const data=structuredClone(fixture.baseline);
 for(const change of row.changes){const tokens=change.path.split('/').slice(1);const key=tokens.pop();let target:any=data;for(const token of tokens)target=target[token];if(change.op==='remove')delete target[key];else if(change.op==='set')target[key]=change.value;else throw Error('fixture operation');}
 const own=validateJsonSchemaSubset(schema,data.document,schema).length===0,independent=Boolean(ajv(data.document));
 assert.equal(own,independent,`${row.name}: schema disagreement`);
 assert.equal(own&&semantics(data.document,data.expected),row.accepted,row.name);
}
console.log(`${fixture.cases.length} cases passed: repo schema validator, AJV and unsigned semantic model`);
