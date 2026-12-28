import { encodeBrowserActorHostEffectV1, decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import schema from "./🧬️.json";
import fixture from "./🔣️.json";
import { decodeRetainedZipPlan, deliverRetainedZipPlan } from "./🟦️.ts";

test("the plan rejects unsafe paths, conflicting members and excess before a read", () => {
  const valid = new Ajv2020().compile(schema);
  expect(valid(fixture.valid)).toBe(true);
  for (const path of fixture.invalidPaths) {
    expect(() => decodeRetainedZipPlan(JSON.stringify({ version: 1, revision: fixture.valid.revision, entries: [{ path, text: "" }] })), path).toThrow();
  }
  for (const entries of [
    [{ path: "A", text: "" }, { path: "a", text: "" }],
    [{ path: "A", text: "" }, { path: "a/a", text: "" }],
    [{ path: "doc", base64: "ABC" }],
    [{ path: "doc", text: "", reference: "invalid" }],
    [{ path: "doc", reference: fixture.valid.entries[1]!.reference!.replace(":4b", ":750001b") }],
  ]) {
    expect(() => decodeRetainedZipPlan(JSON.stringify({ version: 1, revision: fixture.valid.revision, entries }))).toThrow();
  }
});

test("delivery writes the exact portable ZIP in order and aborts after losing snapshot authority", async () => {
  for (const loseSnapshot of [false, true]) {
    const signal = new AbortController().signal;
    const chunks: Uint8Array[] = [];
    let closed = 0, aborted = 0;
    const transfer = deliverRetainedZipPlan("block.zip", "application/zip", JSON.stringify(fixture.valid), {
      signal,
      active: () => true,
      beginRead: async revision => {
        expect(revision).toBe(fixture.valid.revision);
        return {
        read: async (reference, maximum) => {
          expect(reference).toBe(fixture.valid.entries[1]!.reference);
          expect(maximum).toBe(4);
          return Uint8Array.from(fixture.retainedBytes);
        },
        assertCurrent: async () => {
          if (loseSnapshot) throw new Error("snapshot changed");
        },
        };
      },
      sinkFactory: async () => ({
        write: async chunk => { chunks.push(chunk); },
        close: async () => { closed += 1; },
        abort: async () => { aborted += 1; },
      }),
    });
    if (loseSnapshot) {
      await expect(transfer).rejects.toThrow("snapshot changed");
      expect([closed, aborted]).toEqual([0, 1]);
      continue;
    }
    const written = await transfer;
    const zip = Buffer.concat(chunks);
    expect(written).toBe(zip.length);
    const files = unzipSync(zip);
    expect(Object.keys(files)).toEqual(fixture.valid.entries.map(entry => entry.path));
    expect(new TextDecoder().decode(files["catalog.json"]!)).toBe(fixture.valid.entries[0]!.text);
    expect(Array.from(files["meshes/2.bin"]!)).toEqual(fixture.retainedBytes);
    expect(Array.from(files["meshes/3.bin"]!)).toEqual(fixture.inlineBytes);
    expect([closed, aborted]).toEqual([1, 0]);
  }
});

test("an invalid GLB never commits the retained catalog", async () => {
  let committed = false;
  let discarded = false;
  const plan = structuredClone(fixture.valid);
  plan.entries[1]!.path = "meshes/2.glb";
  await expect(deliverRetainedZipPlan("block.zip", "application/zip", JSON.stringify(plan), {
    signal: new AbortController().signal,
    active: () => true,
    beginRead: async () => ({ read: async () => Uint8Array.from(fixture.retainedBytes), assertCurrent: async () => {} }),
    sinkFactory: async () => ({
      write: async () => {}, close: async () => { committed = true; }, abort: async () => { discarded = true; },
    }),
  })).rejects.toThrow("invalid-glb");
  expect([committed, discarded]).toEqual([false, true]);
});

test("the signed host effect Pack leaves room for a maximum-sized retained plan", () => {
  const minimum = { version: 1, revision: fixture.valid.revision, entries: [{ path: "catalog.json", text: "" }] };
  const border = 255 * 1024;
  minimum.entries[0]!.text = "a".repeat(border - Buffer.byteLength(JSON.stringify(minimum)));
  const data = JSON.stringify(minimum);
  expect(Buffer.byteLength(data)).toBe(border);
  const suffix = ".puzzle-catalog.zip";
  const filename = "a".repeat(255 - suffix.length) + suffix;
  const effect = { tag: "download-media-export", val: { filename, mimeType: "application/zip", data, encoding: "retained-zip-v1" } };
  const packed = encodeBrowserActorHostEffectV1(effect);
  expect(packed.length).toBeLessThanOrEqual(256 * 1024);
  expect(decodeBrowserActorHostEffectsV1([packed])).toEqual([{ downloadMediaExport: effect.val }]);
});
