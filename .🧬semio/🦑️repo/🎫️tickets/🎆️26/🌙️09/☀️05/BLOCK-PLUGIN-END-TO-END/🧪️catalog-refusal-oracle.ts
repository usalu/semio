import Ajv2020 from "ajv";
import { diagnosticControlledSchema } from "@semio-tech/framework-diagnostic-ts/testing/fixtures";
import { valueRefusalSchema } from "@semio-tech/framework/value/testing/fixtures";
import { strict as assert } from "node:assert";
import law from "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✍️artifact-editor/📥️catalog-file/🔣️refusal.json";
const ajv = new Ajv2020({strict:true}).addSchema(valueRefusalSchema).addSchema(diagnosticControlledSchema); const valid = ajv.getSchema(`${diagnosticControlledSchema.$id}#/$defs/Fault`)!;
for (const row of Object.values(law)) {
  const fault = {origin:"app",code:row.code,severity:"error",message:row.code,scope:{},retryable:false,retainedProgress:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0}};
  assert.ok(valid(fault), JSON.stringify(valid.errors));
}
console.log(JSON.stringify({cases:Object.keys(law),oracle:"Ajv",valid:true}));
