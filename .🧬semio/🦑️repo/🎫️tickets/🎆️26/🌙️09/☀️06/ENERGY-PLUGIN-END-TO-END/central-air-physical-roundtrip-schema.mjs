import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const require=createRequire(resolve('package.json')), Ajv=require('ajv');
const root=dirname(fileURLToPath(import.meta.url));
const read=name=>JSON.parse(readFileSync(resolve(root,name),'utf8'));
const validate=new Ajv({strict:true}).compile(read('central-air-physical-roundtrip.schema.json'));
const fixture=read('central-air-physical-roundtrip.fixture.json');assert(validate(fixture),JSON.stringify(validate.errors));
for(const change of [d=>delete d.nativeIdentities.manager,d=>d.nativeIdentities.zone=-1,d=>delete d.records[0].kind,d=>d.records[0].checks={},d=>d.absentKinds.push(d.absentKinds[0])]){
 const doc=structuredClone(fixture);change(doc);assert.equal(validate(doc),false);
}
console.log('PASS physical fixture and 5 malformed cases');
