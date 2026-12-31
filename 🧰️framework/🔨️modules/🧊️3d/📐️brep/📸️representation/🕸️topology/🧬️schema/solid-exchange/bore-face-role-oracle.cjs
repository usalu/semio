'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const Ajv=require('ajv');
const read=name=>JSON.parse(fs.readFileSync(path.join(__dirname,name),'utf8'));
const cases=read('bore-face-role-cases.json');
const validate=new Ajv({strictTuples:false}).compile(read('bore-face-role.schema.json'));
assert.ok(validate(cases),JSON.stringify(validate.errors));
for(const row of cases) {const bad=structuredClone(row);bad.roles[6]='stock';assert.equal(validate([bad,bad,bad,bad]),false);}
console.log(JSON.stringify({cases:cases.length,invalidCases:cases.length}));
