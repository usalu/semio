import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {resolve} from 'node:path';
const base=resolve('✏️s/🔌️plugins/📑️tender');
const {readXml}=await import(pathToFileURL(resolve(base,'formats/xml.ts')).href);
const fixture=JSON.parse(readFileSync(resolve(base,'🗿️artifacts/onorm/🧪️commercial.json'),'utf8'));
const input=readFileSync(resolve(base,'🗿️artifacts/🧪️exchange/onorm-basic.onlv'),'utf8');
for(const c of fixture.cases){let xml=input;for(const [a,b] of c.replace){assert.ok(xml.includes(a),c.name);xml=xml.replace(a,b)}if(c.error)assert.throws(()=>readXml(xml),new RegExp(c.error,'i'),c.name);else assert.deepEqual(readXml(xml).commercial??[],c.warnings,c.name)}
console.log(`browser parity ${fixture.cases.length}/${fixture.cases.length}`);
