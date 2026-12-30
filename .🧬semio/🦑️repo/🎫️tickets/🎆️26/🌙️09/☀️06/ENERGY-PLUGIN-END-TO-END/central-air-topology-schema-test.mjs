import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const require=createRequire(resolve('package.json'));
const Ajv=require('ajv');
const root=dirname(fileURLToPath(import.meta.url));
const read=name=>JSON.parse(readFileSync(resolve(root,name),'utf8'));
const valid=new Ajv({allErrors:true}).compile(read('central-air-topology.schema.json'));
const fixture=read('central-air-topology.fixture.json');
assert.ok(valid(fixture),JSON.stringify(valid.errors));
for(const change of [d=>d.objects[0].name='Zürich',d=>d.objects[0].name=' ',d=>d.objects[0].extra=1,d=>delete d.references[0].target,d=>d.objects[0].space='other']){
 const doc=structuredClone(fixture);change(doc);assert.equal(valid(doc),false);
}
console.log('PASS Ajv baseline and 5 schema refusals');
