import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const require=createRequire(resolve('package.json'));
const Ajv=require('ajv');
const root=dirname(fileURLToPath(import.meta.url));
const read=name=>JSON.parse(readFileSync(resolve(root,name),'utf8'));
const validate=new Ajv({allErrors:true}).compile(read('compact-complete-day.schema.json'));
const fixture=read('compact-complete-day.fixture.json');
assert.ok(validate(fixture),JSON.stringify(validate.errors));
for(const change of [d=>delete d.cases[0].accepted,d=>d.cases[0].fields.push({}),d=>d.cases[0].accepted='true',d=>d.cases[0].extra=0]){
 const doc=structuredClone(fixture);change(doc);assert.equal(validate(doc),false);
}
console.log(`PASS Ajv ${fixture.cases.length} cases and 4 structural refusals`);
