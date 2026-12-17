/** ⚖️ Compare the language-neutral containment cases with Ajv's independent schema evaluation. */
import Ajv2020 from "ajv/dist/2020.js";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const schema=JSON.parse(readFileSync(new URL("./worker-containment-contract-dec13.schema.json",import.meta.url),"utf8"));
const cases=JSON.parse(readFileSync(new URL("./worker-containment-cases-dec13.json",import.meta.url),"utf8"));
const ajv=new Ajv2020({strict:true});ajv.addSchema(schema);
const admit=ajv.compile({allOf:[{$ref:schema.$id+"#/$defs/backend"},{type:"object",properties:{establishedBeforeExecution:{const:true},preventsEscape:{const:true},provesEmpty:{const:true}}}]});
const receipt=ajv.compile({allOf:[{$ref:schema.$id+"#/$defs/receipt"},{type:"object",properties:{identity:{const:{id:"job-a",generation:"one"}}}}]});
for(const row of cases.backends)assert.equal(admit(row.backend),row.admit,row.name);
for(const row of cases.receipts)assert.equal(receipt(row.receipt),row.release,row.name);
console.log(JSON.stringify({backendCases:cases.backends.length,receiptCases:cases.receipts.length}));
