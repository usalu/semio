import Ajv from 'ajv';
import {readFileSync} from 'node:fs';
const schema=JSON.parse(readFileSync(new URL('./stdio-manifest-selection.schema.json',import.meta.url)));
const fixture=JSON.parse(readFileSync('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/cargo-request-vectors.json'));
const validate=new Ajv({strict:false}).compile(schema);
for(const row of fixture){if(validate(row.selection)!==row.valid)throw Error(row.name);}
console.log(`${fixture.length} shared vectors match Ajv`);
