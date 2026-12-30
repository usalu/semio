import { readFile } from 'node:fs/promises';
import Ajv2020 from 'ajv/dist/2020.js';
const schema=JSON.parse(await readFile(new URL('./bim-bound-pure-wire.schema.json',import.meta.url),'utf8'));
const vector=JSON.parse(await readFile(new URL('./bim-bound-pure-wire.vectors.json',import.meta.url),'utf8'));
const valid=new Ajv2020({strict:true}).compile(schema);
if(!valid(vector)) throw new Error(JSON.stringify(valid.errors));
console.log('bound wire fixture conforms to schema');
