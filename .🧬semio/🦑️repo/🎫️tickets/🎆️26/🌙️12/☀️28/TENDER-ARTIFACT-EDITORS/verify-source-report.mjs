import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const local=pathToFileURL(process.cwd()+"/");
const Ajv=createRequire(local)("ajv");
const {commercialXml}=await import(new URL("formats/commercial-xml.ts",local));
const {commercialSia}=await import(new URL("formats/commercial-sia.ts",local));
const schema=async name=>JSON.parse(await readFile("🗿️artifacts/tendering/"+name+".json","utf8"));
const validate=new Ajv().addSchema(await schema("schema")).compile(await schema("commercial-source.schema"));
for (const ext of ["x84","onlv","e1s","crbx"]){
 const report=ext==="x84"||ext==="onlv"?commercialXml(await readFile("🧪️tests/source-terms."+ext,"utf8")):await commercialSia(await readFile(join(process.env.T,"🗑️generated/commercial-source-sia/source-conditions."+ext)),ext==="crbx");
 assert.ok(validate(report),JSON.stringify(validate.errors));
 assert.ok(report.limited);
 console.log(report.format,report.fields.length);
}
