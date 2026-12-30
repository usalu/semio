import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv from 'ajv';
import {run} from './pdf-field-draft-model.mjs';
const load=f=>JSON.parse(readFileSync(new URL(f,import.meta.url)));
const data=load('./pdf-field-draft-cases.json');assert.ok(new Ajv().validate(load('./pdf-field-draft.schema.json'),data));
for(const c of data.cases)assert.deepEqual(run(data.base,c.events),c.expected,c.name);
console.log(data.cases.length+' detached owner controls passed');
