/** 📦️ Checks proposed archive-media vectors against existing command wire and independent protobuf varints. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { encodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
const load = createRequire(import.meta.url), pb = load("protobufjs/minimal"), Ajv = load("ajv/dist/2020");
const row = JSON.parse(readFileSync(new URL("./🧫️archive-egress-wire.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./🧬️archive-egress-wire.schema.json", import.meta.url), "utf8"));
const validate = new Ajv({strict:true}).compile(schema); assert(validate(row), JSON.stringify(validate.errors));
const h = row.identity;
for (const command of row.commands) {
 const seq = BigInt(command.seq), handle = {...h, operation_id:BigInt(h.operation_id), base_revision:BigInt(h.base_revision), generation:BigInt(h.generation)};
 const value = command.kind === "submit" ? {SubmitMediaExport:{seq,port:row.port,expected_parent_document_id:h.parent_document_id,expected_base_revision:BigInt(h.base_revision),checkpoint_id:null}} : command.kind === "poll" ? {PollMediaExport:{seq,handle}} : command.kind === "take" ? {TakeMediaExportChunk:{seq,handle}} : {CancelMediaExport:{seq,handle}};
 const writer = pb.Writer.create().uint32({submit:37,poll:38,take:40,cancel:39}[command.kind]).uint32(command.seq);
 if(command.kind === "submit") writer.string(row.port).string(h.parent_document_id).uint32(h.base_revision).bool(false);
 else writer.uint32(h.app_instance_id).string(h.parent_document_id).uint32(h.operation_id).uint32(h.base_revision).uint32(h.generation);
 assert.equal(Buffer.from(writer.finish()).toString("hex"),command.hex);
 assert.equal(Buffer.from(encodeAppCommand(value)).toString("hex"),command.hex);
}
const archive=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🔬️unit/archive-stream.json","utf8")); assert.equal(row.archiveHex,archive.expectedHex);
for(const c of row.cases){assert.equal(c.pages.length,c.terminal.length);const complete=c.terminal.at(-1)===true, joined=c.pages.join("");const actual=c.handleGeneration!==h.generation?"refuse":!complete?"retire":joined.length/2===c.expectedTotal&&joined===row.archiveHex?"publish":"refuse";assert.equal(actual,c.outcome,c.id)}
console.log("schema, four existing command encodings and proposed outcomes passed");
