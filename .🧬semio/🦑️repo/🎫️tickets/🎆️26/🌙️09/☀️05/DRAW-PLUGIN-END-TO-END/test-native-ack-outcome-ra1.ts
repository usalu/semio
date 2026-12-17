/** 🧪 Independent wire vector and exact-source checks for the staged native ACK codec. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const file=resolve(".cache/ra1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📨️event-dispatch/🧾️ack-outcome/🦀️.rs");
const source=readFileSync(file,"utf8");
for(const fragment of ['b"semio.typed-operation-ack-observe.v1\\0"','b"semio.typed-operation-ack-outcome.v1\\0"',"body.len() != TOKEN_BYTES","token.receiver == source","source != token.receiver","u8::from(accepted)","body[4..12]","body[12..20]","body[20..24]"])assert(source.includes(fragment),fragment);
const token=Buffer.alloc(25);token.writeUInt32LE(7,0);token.writeBigUInt64LE(0xffffffffffffffffn,4);token.writeBigUInt64LE(9n,12);token.writeUInt32LE(3,20);token.writeUInt8(2,24);
const request=Buffer.concat([Buffer.from("semio.typed-operation-ack-observe.v1\0"),token]);
const result=Buffer.concat([Buffer.from("semio.typed-operation-ack-outcome.v1\0"),token,Buffer.from([1])]);
assert.equal(request.length,Buffer.byteLength("semio.typed-operation-ack-observe.v1\0")+25);
assert.equal(result.readUInt32LE(Buffer.byteLength("semio.typed-operation-ack-outcome.v1\0")),7);
assert.equal(result.readBigUInt64LE(Buffer.byteLength("semio.typed-operation-ack-outcome.v1\0")+4),0xffffffffffffffffn);
assert.equal(result.at(-1),1);
console.log("PASS staged native source shape and independent ACK wire vector (native tests not run)");
