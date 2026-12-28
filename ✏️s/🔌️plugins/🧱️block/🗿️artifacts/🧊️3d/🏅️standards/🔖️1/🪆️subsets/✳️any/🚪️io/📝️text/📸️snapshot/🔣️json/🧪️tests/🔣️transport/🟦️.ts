/** 🧪️ Artifact-owned physical transport corpus and independent oracles. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Buffer} from "node:buffer";
import admission from "../../../../../🧪️tests/🧫️fixtures/🗜️document-zip.json";
import fixture from "./🧫️fixtures/🔣️.json";
import {block3dSnapshotFromJsonText,block3dSnapshotToJsonText} from "./../../🟦️.ts";
const oracle=new Ajv({strict:false});
const word=(number:number):bigint=>{const bytes=Buffer.alloc(8);bytes.writeDoubleBE(number);return bytes.readBigUInt64BE()};
test("Block 3D physical JSON resolves words before canonical snapshot admission",async()=>{
 const owned=await block3dSnapshotFromJsonText(JSON.stringify(fixture.block)),json=JSON.parse(block3dSnapshotToJsonText(owned));
 expect(json.vortices[0].radius.bits).toBe(word(fixture.block.vortices[0]!.radius).toString(16).padStart(16,"0"));
 expect(await block3dSnapshotFromJsonText(JSON.stringify(json))).toEqual(owned);
 expect(oracle.compile({const:json})(JSON.parse(block3dSnapshotToJsonText(owned)))).toBe(true);
});

test("Block3D JSON text matches the native archive document policy", async () => {
  const snapshot = await block3dSnapshotFromJsonText(JSON.stringify(fixture.block));
  const canonical = block3dSnapshotToJsonText(snapshot);
  const errors = {
    "escaped-duplicate-schema": "duplicate-member",
    "excessive-nesting": "depth-budget",
    "trailing-value": "malformed-json",
  };
  for (const { id, prefix, extraDepth, suffix, accepted } of admission.jsonDocumentCases) {
    const deep = extraDepth ? `"unknown":${"[".repeat(extraDepth)}null${"]".repeat(extraDepth)},` : "";
    const text = `{${prefix}${deep}${canonical.slice(1)}${suffix}`;
    const decoded = block3dSnapshotFromJsonText(text);
    if (accepted) expect(await decoded).toEqual(snapshot);
    else await expect(decoded).rejects.toMatchObject({ code: errors[id as keyof typeof errors] });
  }
});

test("Block3D JSON reading yields and stops on a cancelled task", async () => {
  const controller = new AbortController();
  const events: number[] = [];
  let yielded = false;
  const text = "😀".repeat(admission.jsonReading.utf8Repeat);
  const reading = block3dSnapshotFromJsonText(JSON.stringify({ ...fixture.block, schema: text }), {
    signal: controller.signal,
    onProgress: progress => events.push(progress.bytes),
    yield: async () => { yielded = true; controller.abort(); },
  });
  await expect(reading).rejects.toMatchObject({ code: "cancelled" });
  expect(yielded).toBe(true);
  expect(events).toHaveLength(2);
  expect(events[0]).toBe(0);
  expect(events[1]).toBeGreaterThan(4096);
  expect(events[1]).toBeLessThan(Buffer.byteLength(text));
});
