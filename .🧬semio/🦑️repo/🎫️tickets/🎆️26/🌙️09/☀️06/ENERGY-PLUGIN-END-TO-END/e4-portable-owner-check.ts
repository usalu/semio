import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import assert from "node:assert/strict";
import Ajv from "ajv";
const data=JSON.parse(readFileSync(import.meta.dir+"/e4-portable-owner-preimages.json","utf8"));
const schema={type:"object",additionalProperties:false,required:["sourceCut","owner","inputs","moved"],properties:{sourceCut:{const:"e4eedb829d55"},owner:{const:"file-transfer"},inputs:{type:"array",minItems:8,maxItems:8,items:{type:"object",additionalProperties:false,required:["path","sha256"],properties:{path:{type:"string",minLength:1},sha256:{type:"string",pattern:"^[0-9a-f]{64}$"}}}},moved:{type:"array",minItems:5,maxItems:5,uniqueItems:true,items:{type:"string"}}}};
assert.ok(new Ajv().validate(schema,data));const patch=readFileSync(import.meta.dir+"/e4-portable-owner-draft.patch","utf8");
for(const item of data.inputs)assert.equal(createHash("sha256").update(readFileSync(item.path)).digest("hex"),item.sha256,item.path);
for(const name of data.moved){assert.ok(patch.includes("rename from ")&&patch.includes("🌧️portable-capture/"+name),name);const destination=data.inputs[1].path.replace("🦀️.rs","🌧️portable-capture/"+name);assert.ok(resolve(destination).length<=256,destination)}
assert.ok(patch.includes("use crate::file_transfer::portable_capture;"));assert.ok(patch.includes("pub mod portable_capture;"));console.log("PASS Ajv ownership roster, exact e4 SHA-256 preimages and destination path bounds");
