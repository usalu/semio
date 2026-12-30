import fs from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
const base=new URL('.',import.meta.url), schema=JSON.parse(fs.readFileSync(new URL('bim-snap-visible-vectors.schema.json',base))), rows=JSON.parse(fs.readFileSync(new URL('bim-snap-visible-vectors.json',base)));
const validate=new Ajv2020().compile(schema);if(!validate(rows))throw Error(JSON.stringify(validate.errors));
for(const r of rows)if(r.owners.every(o=>o===null||!r.hidden.includes(o))!==r.admitted)throw Error('owner visibility');
console.log('schema and owner visibility cases passed');
