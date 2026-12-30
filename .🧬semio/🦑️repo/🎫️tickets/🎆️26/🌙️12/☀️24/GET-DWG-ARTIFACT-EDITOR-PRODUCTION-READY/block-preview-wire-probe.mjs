import assert from "node:assert/strict";
import Ajv from "ajv";
import protobuf from "protobufjs";
import { readFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema/";
const schema = JSON.parse(await readFile(root+"🔣️.json","utf8"));
schema.definitions.blockPreview = {type:"object",properties:{sourceVersion:{enum:["AC1015","AC1018","AC1021"]},bytes:{type:"array",items:{type:"integer",minimum:0,maximum:255}}},required:["sourceVersion","bytes"],additionalProperties:false};
schema.definitions.tableRecordBody.properties.value.properties.blockPreview = {anyOf:[{$ref:"#/definitions/blockPreview"},{type:"null"}]};
const check = new Ajv({strict:false}).compile({$ref:"#/definitions/tableRecordBody",definitions:schema.definitions});
const common = {name:"L",xrefResolution:0};
const preview = {sourceVersion:"AC1018",bytes:[0,255]};
assert.equal(check({kind:"blockHeader",value:{common,blockPreview:preview}}),true);
assert.equal(check({kind:"blockHeader",value:{common,blockPreview:{...preview,bytes:[256]}}}),false);
assert.equal(check({kind:"layer",value:{common,blockPreview:preview}}),true);
console.log("DIAGNOSTIC: generic table schema accepts a layer with blockPreview");
for (const prefix of ["","📸️snapshot/","🔺️diff/"]) {
  const text = (await readFile(root+prefix+"🛰️.proto","utf8")).replace(
    "message DwgTableRecordValue { DwgTableRecordCommon common = 1; }",
    "message DwgBlockPreview { string source_version = 1; bytes bytes = 2; }\nmessage DwgTableRecordValue { DwgTableRecordCommon common = 1; DwgBlockPreview block_preview = 2; }");
  const parsed = protobuf.parse(text), type = parsed.root.lookupType("DwgBlockPreview");
  const packed = type.encode(type.fromObject(preview)).finish(), restored = type.decode(packed);
  assert.deepEqual(type.toObject(restored,{bytes:Array}).bytes,[0,255]);
  assert.equal(type.toObject(restored,{bytes:String}).bytes,"AP8=");
  console.log(prefix||"root","binary bytes round-trip; ProtoJSON bytes are base64");
}
