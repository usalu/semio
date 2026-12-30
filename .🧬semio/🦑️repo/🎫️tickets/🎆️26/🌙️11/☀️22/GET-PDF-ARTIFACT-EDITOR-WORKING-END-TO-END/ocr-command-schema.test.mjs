import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const Ajv = createRequire(import.meta.url)("ajv");
const read = name => JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const ajv = new Ajv({allErrors:true});
ajv.addSchema(read("./ocr-custody.schema.json"),"urn:semio:ticket:ocr-custody");
const validate = ajv.compile(read("./ocr-command.schema.json"));
const custody = read("./ocr-custody-vectors.json").base;
for (const value of [
  {kind:"ocr-begin",page:2,language:"en"},
  {kind:"ocr-begin",page:2,language:"de"},
  {kind:"ocr-apply",custody,proposal:"4611686018427387926"}
]) assert.ok(validate(value),JSON.stringify(validate.errors));
for (const value of [
  {kind:"ocr-begin",page:2,language:"fr"},
  {kind:"ocr-begin",page:-1,language:"en"},
  {kind:"ocr-apply",custody,proposal:"0"},
  {kind:"ocr-apply",custody,proposal:"1",words:[]},
  {kind:"ocr-apply",proposal:"1"}
]) assert.equal(validate(value),false);
console.log("8 OCR command-schema shape cases passed");
