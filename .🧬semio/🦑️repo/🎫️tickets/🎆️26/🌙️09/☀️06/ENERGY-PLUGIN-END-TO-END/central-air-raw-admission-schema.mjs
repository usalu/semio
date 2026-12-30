import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const require=createRequire(resolve('package.json')), Ajv=require('ajv'),dir=dirname(fileURLToPath(import.meta.url));
const read=name=>JSON.parse(readFileSync(resolve(dir,name),'utf8'));
const validate=new Ajv({strict:true}).compile(read('central-air-raw-admission.schema.json')),fixture=read('central-air-raw-admission.fixture.json');
assert(validate(fixture),JSON.stringify(validate.errors));
for(const change of [d=>delete d.cases[0].accepted,d=>d.cases[0].commit='yes',d=>d.cases[0].change='unknown',d=>d.cases[0].extra=0]){
 const doc=structuredClone(fixture);change(doc);assert.equal(validate(doc),false);
}
console.log(`PASS ${fixture.cases.length} raw vectors and four malformed forms`);
