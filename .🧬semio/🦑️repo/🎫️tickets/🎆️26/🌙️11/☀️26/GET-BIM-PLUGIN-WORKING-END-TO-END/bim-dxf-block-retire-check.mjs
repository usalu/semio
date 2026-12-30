import fs from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
const base=new URL('.',import.meta.url), read=f=>JSON.parse(fs.readFileSync(new URL(f,base)));
const row=read('bim-dxf-block-retire.json'), validate=new Ajv2020().compile(read('bim-dxf-block-retire.schema.json'));
if(!validate(row))throw Error(JSON.stringify(validate.errors));
if(row.done.length!==row.remaining.length)throw Error('unaligned turns');
console.log('cleanup vectors match schema');
