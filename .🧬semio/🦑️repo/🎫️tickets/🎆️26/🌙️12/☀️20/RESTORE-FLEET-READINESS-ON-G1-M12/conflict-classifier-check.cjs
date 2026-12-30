const fs=require('fs');const path=require('path');const assert=require('assert').strict;const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'conflict-classifier.schema.json'))),fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'conflict-classifier-cases.json')));
const validate=new Ajv({allErrors:true,strict:false}).compile(schema),fields=['working','staged','heldQueue','observedSnapshot'];
function equal(a,b){if(a.operation!==b.operation)return false;switch(a.operation){case 'delete':return true;case 'link':return a.target===b.target;case 'put':return a.sha256===b.sha256&&a.bytes===b.bytes&&a.executable===b.executable;default:throw Error('operation');}}
for(const row of fixture.cases){const value=Object.fromEntries(fields.map((field,i)=>[field,structuredClone(fixture.states[row.values[i]])]));assert.equal(Boolean(validate(value)),row.valid,row.name);if(!row.valid)continue;
 const same=[],bothNull=[];for(let i=0;i<fields.length;i++)for(let j=i+1;j<fields.length;j++){const a=value[fields[i]],b=value[fields[j]],key=fields[i]+'|'+fields[j];if(a===null&&b===null)bothNull.push(key);else if(a!==null&&b!==null&&equal(a,b))same.push(key);}
 assert.deepEqual(same,row.same,row.name+' same');assert.deepEqual(bothNull,row.bothNull,row.name+' both-null');
}
const extra={...Object.fromEntries(fields.map(name=>[name,null])),ignored:'not-allowed'};assert(!validate(extra));
console.log(`${fixture.cases.length} independent AJV/Node semantic cases passed; no winner or authority`);
