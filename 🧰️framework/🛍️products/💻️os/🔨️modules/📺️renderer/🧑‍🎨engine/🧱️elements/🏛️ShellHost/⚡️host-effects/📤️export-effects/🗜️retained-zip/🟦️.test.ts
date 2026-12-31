import { encodeBrowserActorHostEffectV1, decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import schema from "./🧬️.json";
import fixture from "./🔣️.json";
import { createSegmentedDownloadSink } from "../../../../📤️SegmentedDownload/🟦️.ts";
import { decodeRetainedZipPlan, deliverRetainedZipPlan } from "./🟦️.ts";

const manifestText = fixture.valid.entries[0]!.text, retainedReference = fixture.valid.entries[1]!.reference;
if (typeof manifestText !== "string" || typeof retainedReference !== "string") throw Error("Invalid ZIP test fixture");

test("ZIP progress counts bytes and cancellation aborts the sink without completion", async () => {
  for (const cancel of [false, true]) {
    const controller = new AbortController();
    const progress: [number, number][] = [];
    const chunks: Uint8Array[] = [];
    let closed = 0, aborted = 0;
    const result = deliverRetainedZipPlan("block.zip", "application/zip", JSON.stringify(fixture.valid), {
      signal: controller.signal, active: () => true,
      progress: (completed, total) => { progress.push([completed, total]); if (cancel && completed > 0) controller.abort(); },
      beginRead: async () => ({ readRange: async (_reference, from, to) => Uint8Array.from(fixture.retainedBytes).subarray(from, to), assertCurrent: async () => {} }),
      sinkFactory: async () => ({ write: async chunk => { chunks.push(chunk); }, close: async () => { closed++; }, abort: async () => { aborted++; } }),
    });
    if (cancel) {
      await expect(result).rejects.toThrow();
      expect([closed, aborted]).toEqual([0, 1]);
      expect(progress.every(([completed, total]) => completed < total)).toBe(true);
    } else {
      const written = await result;
      expect([closed, aborted]).toEqual([1, 0]);
      expect(progress.at(-1)).toEqual([written, written]);
      expect(progress.every(([completed, total], i) => total === written && completed <= total && (i === 0 || completed >= progress[i - 1]![0]))).toBe(true);
      expect(Buffer.concat(chunks).length).toBe(written);
    }
  }
});

test("file sink progress completes only after a successful close", async () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, "showSaveFilePicker");
  try {
    for (const failClose of [false, true]) {
      const chunks: Uint8Array[] = [];
      const progress: [number, number][] = [];
      let closed = 0, aborted = 0;
      Object.defineProperty(globalThis, "showSaveFilePicker", { configurable: true, value: async () => ({
        createWritable: async () => ({
          write: async (bytes: Uint8Array) => { chunks.push(bytes.slice()); },
          close: async () => { closed++; if (failClose) throw new Error("close failed"); },
          abort: async () => { aborted++; },
        }),
      }) });
      const result = deliverRetainedZipPlan("block.zip", "application/zip", JSON.stringify(fixture.valid), {
        signal: new AbortController().signal, active: () => true,
        beginRead: async () => ({ readRange: async (_reference, from, to) => Uint8Array.from(fixture.retainedBytes).subarray(from, to), assertCurrent: async () => {} }),
        sinkFactory: createSegmentedDownloadSink,
        progress: (completed, total) => { progress.push([completed, total]); },
      });
      if (failClose) {
        await expect(result).rejects.toThrow("close failed");
        expect([closed, aborted]).toEqual([1, 1]);
        expect(progress.every(([completed, total]) => completed < total)).toBe(true);
      } else {
        const written = await result;
        expect([closed, aborted]).toEqual([1, 0]);
        expect(progress.at(-1)).toEqual([written, written]);
        expect(Buffer.concat(chunks).length).toBe(written);
        expect(Array.from(unzipSync(Buffer.concat(chunks))["meshes/2.bin"]!)).toEqual(fixture.retainedBytes);
      }
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "showSaveFilePicker", previous);
    else Reflect.deleteProperty(globalThis, "showSaveFilePicker");
  }
});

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
    [{ path: "doc", reference: fixture.valid.entries[1]!.reference!.replace(":4b", ":3145728b") }],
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
        readRange: async (reference, from, to, maximum) => {
          expect(reference).toEqual(retainedReference);
          expect([from, to, maximum]).toEqual([0, 4, 65536]);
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
    expect(new TextDecoder().decode(files["catalog.json"]!)).toEqual(manifestText);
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
    beginRead: async () => ({ readRange: async (_reference, from, to) => Uint8Array.from(fixture.retainedBytes).subarray(from, to), assertCurrent: async () => {} }),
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

test("a retained GLB can use the archive budget with exact ZIP framing", async () => {
  const limits = fixture.storedBudget;
  const path = "meshes/0.glb";
  const allowance = limits.archiveBytes - limits.directoryEndBytes -
    2 * limits.browserRecordOverhead - 2 * ("catalog.json".length + path.length) - 2;
  const bytes = Buffer.alloc(allowance);
  bytes.write("glTF");
  bytes.writeUInt32LE(2, 4);
  bytes.writeUInt32LE(bytes.length, 8);
  bytes.writeUInt32LE(4, 12);
  bytes.write("JSON{}  ", 16);
  bytes.writeUInt32LE(bytes.length - 32, 24);
  bytes.write("BIN", 28);
  bytes.fill(0x74, 32);
  const reference = (size: number) => fixture.valid.entries[1]!.reference!.replace(":4b", ":" + size + "b");
  const makePlan = (size: number) => JSON.stringify({
    version: 1, revision: fixture.valid.revision,
    entries: [{ path: "catalog.json", text: "{}" }, { path, reference: reference(size) }],
  });
  const admitted = decodeRetainedZipPlan(makePlan(allowance));
  expect(admitted.archiveBytes).toBe(limits.archiveBytes);
  expect(admitted.entries[1]?.size).toBe(allowance);
  expect(() => decodeRetainedZipPlan(makePlan(allowance + 1))).toThrow("retained-zip.extent");

  const parts: Uint8Array[] = [];
  let closed = false, consumed = 0;
  const emitted = await deliverRetainedZipPlan("block.zip", "application/zip", makePlan(bytes.length), {
    signal: new AbortController().signal,
    active: () => true,
    beginRead: async () => ({
      readRange: async (url, from, to, maximum) => {
        expect(url).toBe(reference(bytes.length));
        expect(from).toBe(consumed);
        expect(to - from).toBeLessThanOrEqual(maximum);
        expect(maximum).toBe(65536);
        consumed = to;
        return bytes.subarray(from, to);
      },
      assertCurrent: async () => {},
    }),
    sinkFactory: async () => ({
      write: async chunk => { parts.push(chunk); },
      close: async () => { closed = true; },
      abort: async () => {},
    }),
  });
  const archive = Buffer.concat(parts);
  expect(closed).toBe(true);
  expect(consumed).toBe(bytes.length);
  expect(emitted).toBe(limits.archiveBytes);
  expect(archive.length).toBe(emitted);
  expect(Buffer.from(unzipSync(archive)[path]!)).toEqual(bytes);
});

test("download names use UTF-8 filesystem limits", async () => {
  const deliver = (name: string) => deliverRetainedZipPlan(name, "application/zip", JSON.stringify(fixture.valid), {
    signal: new AbortController().signal,
    active: () => true,
    beginRead: async () => ({ readRange: async (_reference, from, to) => Uint8Array.from(fixture.retainedBytes).subarray(from, to), assertCurrent: async () => {} }),
    sinkFactory: async () => { throw new Error("opened archive sink"); },
  });
  const boundary = `${"é".repeat(125)}a.zip`;
  expect(Buffer.byteLength(boundary)).toBe(255);
  await expect(deliver(boundary)).rejects.toThrow("opened archive sink");
  for (const name of [`${"é".repeat(126)}.zip`, "catalog:1.zip", "catalog\u0085.zip"]) {
    await expect(deliver(name)).rejects.toThrow("retained-zip.invalid-download");
  }
});

test("retained text uses exact UTF-8 bytes and refuses malformed Unicode before I/O", async () => {
  const { value, utf8, invalidJSONEscapes } = fixture.textEncoding;
  const plan = JSON.stringify({ version: 1, revision: fixture.valid.revision, entries: [{ path: "catalog.json", text: value }] });
  const valid = new Ajv2020().compile(schema);
  expect(valid(JSON.parse(plan))).toBe(true);
  for (const escape of invalidJSONEscapes) {
    const invalid = plan.replace(JSON.stringify(value), '"' + escape + '"');
    expect(valid(JSON.parse(invalid))).toBe(false);
    expect(() => decodeRetainedZipPlan(invalid)).toThrow("retained-zip.invalid-plan");
  }
  const chunks: Uint8Array[] = [];
  const written = await deliverRetainedZipPlan("block.zip", "application/zip", plan, {
    signal: new AbortController().signal, active: () => true,
    beginRead: async () => ({ readRange: async () => { throw new Error("unexpected-read"); }, assertCurrent: async () => {} }),
    sinkFactory: async () => ({ write: async chunk => { chunks.push(chunk); }, close: async () => {}, abort: async () => {} }),
  });
  expect(written).toBe(22 + 92 + 2 * "catalog.json".length + utf8.length);
  expect(Array.from(unzipSync(Buffer.concat(chunks))["catalog.json"]!)).toEqual(utf8);
});
