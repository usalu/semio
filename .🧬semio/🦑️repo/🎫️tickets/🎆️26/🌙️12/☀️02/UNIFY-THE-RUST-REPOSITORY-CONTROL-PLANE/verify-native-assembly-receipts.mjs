/** 🧾️ Cross-check the maintained native manifest vectors with the independent Ajv schema engine. */
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";

const [ajvModule,schemaFile,corpusFile]=process.argv.slice(2);
const {default:Ajv}=await import(pathToFileURL(ajvModule).href);
const read=async file=>JSON.parse(await readFile(file,"utf8"));
const schema=await read(schemaFile),corpus=await read(corpusFile);
const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/AssemblyReceipt"});
const rows=corpus.cases.filter(row=>row.id.startsWith("assembly-receipt-"));
assert.equal(rows.length,10);
for(const row of rows){
 const value=row.sets[0].value, keys=value.inventories?.map(leaf=>`${leaf.namespace}:${leaf.digest}`)??[];
 const result=validate(value)&&JSON.stringify(keys)===JSON.stringify([...new Set(keys)].sort());
 assert.equal(result,row.expected,row.id+": "+JSON.stringify(validate.errors));
}
console.log(`Ajv and authored receipt vectors agree on ${rows.length} cases`);
