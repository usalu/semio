const Ajv2020 = require("ajv/dist/2020");
const fs = require("node:fs"), path = require("node:path");
const schema = JSON.parse(fs.readFileSync(path.join(import.meta.dir, "ifc-bcf-pair-receipt.schema.json"), "utf8"));
const receipt = JSON.parse(fs.readFileSync(path.join(import.meta.dir, "🗑️generated/ifc-bcf-deterministic-receipt.json"), "utf8"));
const validate = new Ajv2020({allErrors:true}).compile(schema);
if (!validate(receipt)) throw Error(JSON.stringify(validate.errors));
for (const [key, value] of [["dialect", "ifc5"], ["extra", true]]) {
 const candidate = {...receipt, [key]:value};
 if (validate(candidate)) throw Error(`invalid ${key} accepted`);
}
console.log("Ajv accepted the produced receipt and rejected two schema mutations");
