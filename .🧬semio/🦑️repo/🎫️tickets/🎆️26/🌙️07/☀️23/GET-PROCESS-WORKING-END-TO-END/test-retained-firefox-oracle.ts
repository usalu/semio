/** ⚖️ Independently classify the shared lane fixtures with JSON Schema. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
const cases=JSON.parse(readFileSync(new URL("./retained-firefox-cases.json",import.meta.url),"utf8"));
const validate=new Ajv().compile({type:"object",required:["lane","busy","manifest"],properties:{lane:{const:"original"},busy:{const:false},manifest:{const:"matching"}}});
for(const row of cases) if(validate(row)!==row.accept)throw Error(`Schema disagrees on ${row.name}`);
console.log(`${cases.length} independent JSON Schema cases passed`);
