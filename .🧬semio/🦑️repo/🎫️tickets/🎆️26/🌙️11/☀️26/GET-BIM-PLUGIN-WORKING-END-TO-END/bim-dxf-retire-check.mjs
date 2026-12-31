import fs from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
const read = f => JSON.parse(fs.readFileSync(new URL(f, import.meta.url)));
const row = read('bim-dxf-retire-vectors.json');
const validate = new Ajv2020().compile(read('bim-dxf-retire-vectors.schema.json'));
if (!validate(row)) throw Error(JSON.stringify(validate.errors));
const actual = {paths:row.pathCount, points:row.pathCount*row.pointsPerPath, texts:row.texts.length, utf8Bytes:row.texts.reduce((n,s)=>n+Buffer.byteLength(s,'utf8'),0), inserts:row.insertCount};
if (JSON.stringify(actual)!==JSON.stringify(row.expected)) throw Error(JSON.stringify(actual));
console.log('AJV validated the fixture and Node UTF-8 oracle matched the counts');
