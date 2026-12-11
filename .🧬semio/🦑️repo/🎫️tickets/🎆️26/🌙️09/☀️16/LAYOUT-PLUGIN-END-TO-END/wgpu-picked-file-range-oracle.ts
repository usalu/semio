import assert from "node:assert/strict";
import { createWgpuPageHostIo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";
import { createWgpuPickedFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🛬️picked-files/🟦️.ts";
import fixture from "./wgpu-picked-file-route-custody.json" with { type: "json" };

const { prefixBytes, spanBytes, suffixBytes, multiplier, offset } = fixture.rangeEncoding;
const end = prefixBytes + spanBytes;
const bytes = Uint8Array.from({ length: end + suffixBytes }, (_, index) => (index * multiplier + offset) & 255);
const range = bytes.subarray(prefixBytes, end);
range.slice = () => { throw new Error("the retained range was copied"); };
const io = createWgpuPageHostIo({ ...createWgpuPickedFiles(), read: async () => range });
const encoded = await io(JSON.stringify({ op: "read-picked-file", token: 1, start: prefixBytes, end }), null);
assert.equal(encoded, Buffer.from(bytes.buffer, prefixBytes, spanBytes).toString("base64"));
console.log(`${spanBytes} borrowed bytes matched the independent base64 output`);
