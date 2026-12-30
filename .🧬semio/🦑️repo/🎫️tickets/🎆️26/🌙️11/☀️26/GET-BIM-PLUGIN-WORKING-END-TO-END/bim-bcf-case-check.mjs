import fs from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
const base = new URL('.', import.meta.url);
const schema = JSON.parse(fs.readFileSync(new URL('bim-bcf-case-vectors.schema.json', base)));
const vectors = JSON.parse(fs.readFileSync(new URL('bim-bcf-case-vectors.json', base)));
const validate = new Ajv2020().compile(schema);
if (!validate(vectors)) throw new Error(JSON.stringify(validate.errors));
console.log('BCF UUID vectors conform to schema');
