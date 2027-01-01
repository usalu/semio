import catalogPolicy from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json";
import { encodeBrowserActorHostEffectV1, decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { beginCurrentByteFileReadV1 } from "@semio-tech/framework/browser-bundle/document-query";
import Ajv2020 from "ajv/dist/2020";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import schema from "./🧬️.json";
import fixture from "./🔣️.json";
import { createSegmentedDownloadSink } from "../../../../📤️SegmentedDownload/🟦️.ts";
import { decodeRetainedZipPlan, deliverRetainedZipPlan } from "./🟦️.ts";
import * as retainedZip from "./🟦️.ts";
import { applyDownloadMediaExportEffect } from "../🟦️.ts";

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
    [{ path: "doc", reference: fixture.valid.entries[1]!.reference!.replace(":4b", ":" + (catalogPolicy.const.meshBytes + 1) + "b") }],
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

test("a multi-megabyte retained GLB writes exact bounded ZIP framing", async () => {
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

for (const law of fixture.cancelPending) test("catalog cancellation releases the download during pending " + law.stage, async () => {
  const controller = new AbortController();
  const reason = new Error("cancel pending catalog source");
  const entered = Promise.withResolvers<void>();
  const reply = Promise.withResolvers<string | undefined>();
  const block = Promise.withResolvers<Uint8Array | undefined>();
  let opened = 0, aborted = 0, closed = 0, writes = 0;
  let loads = 0, identityQueries = 0;
  const bytes = Uint8Array.from(fixture.retainedBytes);
  const reference = "semio-blob:" + Buffer.from(blake3(bytes)).toString("hex") + ":" + bytes.length + "b";
  const plan = { ...fixture.valid, entries: fixture.valid.entries.map(entry =>
    entry.reference === retainedReference ? { path: entry.path, reference } : entry) };
  const receipt = (url: string) => JSON.stringify({
    version: 1, revision: fixture.valid.revision, generation: "1", incarnation: "1",
    references: url === "identity" ? [] : [reference.slice("semio-blob:".length)],
  });
  const result = deliverRetainedZipPlan("block.zip", "application/zip", JSON.stringify(plan), {
    signal: controller.signal,
    active: () => true,
    beginRead: revision => beginCurrentByteFileReadV1(async url => {
      if (url !== "identity") return receipt(url);
      const ordinal = ++identityQueries;
      if (!(law.stage === "identity" && ordinal === 1 || law.stage === "before-close" && ordinal === 2)) return receipt(url);
      entered.resolve();
      return reply.promise;
    }, async () => {
      loads++;
      if (law.stage !== "blob") return bytes;
      entered.resolve();
      return block.promise;
    }, { signal: controller.signal, active: () => true }, revision),
    sinkFactory: async () => {
      opened++;
      return {
        write: async () => { writes++; },
        close: async () => { closed++; },
        abort: async () => { aborted++; },
      };
    },
  }).then(() => "delivered", error => error);
  expect(await Promise.race([entered.promise.then(() => "provider pending"), result])).toBe("provider pending");
  controller.abort(reason);
  const writesAtCancellation = writes;
  try {
    expect(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("provider still pending"), 0))])).toBe(reason);
    expect([opened, aborted, closed]).toEqual([law.opened, law.aborted, 0]);
  } finally {
    reply.resolve(receipt("identity"));
    block.resolve(bytes);
    await result;
  }
  expect(writes).toBe(writesAtCancellation);
  expect(loads).toBe(law.stage === "identity" ? 0 : 1);
});


test("a paged retained plan publishes inline and stored meshes in one exact ZIP", async () => {
  const law = fixture.segmentedPlan;
  const glb = Buffer.alloc(law.inlineGlbBytes, 59);
  glb.write("glTF");
  glb.writeUInt32LE(2, 4);
  glb.writeUInt32LE(glb.length, 8);
  glb.writeUInt32LE(4, 12);
  glb.write("JSON{}  ", 16);
  glb.writeUInt32LE(glb.length - 32, 24);
  glb.write("BIN\\0", 28);
  const bytes = new TextEncoder().encode(JSON.stringify({
    ...fixture.valid,
    entries: [...fixture.valid.entries, { path: "meshes/5.glb", base64: glb.toString("base64") }],
  }));
  expect(bytes.length).toBeGreaterThan(law.inlinePlanBytes);
  expect(() => decodeRetainedZipPlan(new TextDecoder().decode(bytes))).toThrow("retained-zip.invalid-plan");
  expect(new Ajv2020().compile(schema)(JSON.parse(new TextDecoder().decode(bytes)))).toBe(true);
  for (const change of [false, true]) {
    const output: Uint8Array[] = [];
    let offset = 0, closed = 0, aborted = 0, ranges = 0;
    const delivery = retainedZip.deliverSegmentedRetainedZipPlan("block.zip", law.operation, "semio-segmented-handle-v1:identity", async operation => {
      expect(operation).toBe(BigInt(law.operation));
      if (offset === bytes.length) return undefined;
      const next = bytes.subarray(offset, offset + law.pageBytes);
      offset += next.length;
      return next;
    }, {
      signal: new AbortController().signal,
      active: () => true,
      beginRead: async revision => {
        expect(revision).toBe(fixture.valid.revision);
        return {
          readRange: async (url, from, to, maximum) => {
            expect(url).toBe(retainedReference);
            expect(maximum).toBe(law.rangeBytes);
            ranges++;
            return Uint8Array.from(fixture.retainedBytes).subarray(from, to);
          },
          assertCurrent: async () => { if (change) throw Error("snapshot moved"); },
        };
      },
      sinkFactory: async (filename, mime) => {
        expect([filename, mime]).toEqual(["block.zip", "application/zip"]);
        return { write: async chunk => { output.push(chunk); }, close: async () => { closed++; }, abort: async () => { aborted++; } };
      },
    });
    if (change) {
      await expect(delivery).rejects.toThrow("snapshot moved");
      expect([closed, aborted]).toEqual([0, 1]);
    } else {
      const length = await delivery;
      const archive = Buffer.concat(output);
      expect(archive.length).toBe(length);
      expect(Buffer.from(unzipSync(archive)["meshes/5.glb"]!)).toEqual(glb);
      expect([...unzipSync(archive)["meshes/2.bin"]!]).toEqual(fixture.retainedBytes);
      expect([closed, aborted]).toEqual([1, 0]);
    }
    expect([offset, ranges]).toEqual([bytes.length, 1]);
  }
});

test("cancelling a pending plan page releases the ZIP delivery without opening a destination", async () => {
  const started = Promise.withResolvers<void>();
  const pending = Promise.withResolvers<Uint8Array | undefined>();
  const controller = new AbortController();
  const reason = new Error("cancel pending plan page");
  let reads = 0, opened = 0;
  const result = retainedZip.deliverSegmentedRetainedZipPlan("block.zip", fixture.segmentedPlan.operation,
    "semio-segmented-handle-v1:identity", async () => {
      reads++;
      started.resolve();
      return pending.promise;
    }, {
      signal: controller.signal, active: () => true,
      beginRead: async () => { throw Error("cancelled plan reached the source"); },
      sinkFactory: async () => { opened++; throw Error("cancelled plan reached the destination"); },
    }).catch(error => error);
  await started.promise;
  controller.abort(reason);
  try {
    expect(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("still waiting"), 0))])).toBe(reason);
  } finally {
    pending.resolve(new TextEncoder().encode(JSON.stringify(fixture.valid)));
    await result;
  }
  expect([reads, opened]).toEqual([1, 0]);
});

test("the shell routes the paged plan through snapshot validation before downloading", async () => {
  const manifest = fixture.textEncoding.value.repeat(4);
  const bytes = new TextEncoder().encode(JSON.stringify({
    ...fixture.valid, entries: [{ path: "catalog.json", text: manifest }],
  }));
  const multibyte = bytes.findIndex(byte => byte >= 0xc0);
  expect(multibyte).toBeGreaterThan(0);
  const pages = [bytes.slice(0, multibyte + 1), bytes.slice(multibyte + 1)];
  const operations: bigint[] = [], requests: string[] = [];
  let finished = 0;
  const name = await applyDownloadMediaExportEffect({
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: () => {} },
    isCurrentEffectOwner: () => true,
    documentTransferRef: { current: { trackDocumentTransfer: () => ({
      signal: new AbortController().signal, progress: () => {}, finish: () => { finished++; },
    }) } },
    effect: { downloadMediaExport: {
      filename: "block.zip", mimeType: retainedZip.RETAINED_ZIP_PLAN_MEDIA_TYPE,
      encoding: "semio-segmented-handle-v1:identity", data: fixture.segmentedPlan.operation,
    } },
    baseSession: { pluginId: "block", instanceId: 1 },
    effectOwner: { plugin: null, browserActor: {
      takeSegmentedDownloadChunk: async (operation: bigint) => { operations.push(operation); return pages.shift(); },
      queryCurrentByteReference: async (request: string) => {
        requests.push(request);
        return JSON.stringify({ version: 1, revision: fixture.valid.revision, generation: "1", incarnation: "1", references: [] });
      },
    } },
  } as unknown as Parameters<typeof applyDownloadMediaExportEffect>[0]);
  expect(name).toBe("Exported “block.zip”.");
  expect(operations).toEqual(Array(3).fill(BigInt(fixture.segmentedPlan.operation)));
  expect(requests).toEqual(["identity", "identity"]);
  expect(finished).toBe(1);
});

test("an over-budget paged plan never opens the snapshot reader or the destination", async () => {
  const { operation, maximumPlanBytes, pageBytes } = fixture.segmentedPlan;
  const page = new Uint8Array(pageBytes).fill(32);
  let emitted = 0, touched = 0;
  await expect(retainedZip.deliverSegmentedRetainedZipPlan("block.zip", operation, "semio-segmented-handle-v1:identity", async () => {
    emitted += page.length;
    return page;
  }, {
    signal: new AbortController().signal, active: () => true,
    beginRead: async () => { touched++; throw Error("unexpected source"); },
    sinkFactory: async () => { touched++; throw Error("unexpected sink"); },
  })).rejects.toThrow("segmented-download-total-over-cap");
  expect(emitted).toBe(maximumPlanBytes + pageBytes);
  expect(touched).toBe(0);
});

test("an entire 64 MiB retained GLB fits with other members at the exact ZIP limit", () => {
  const { meshBytes, streamedArchiveBytes } = catalogPolicy.const;
  const { browserRecordOverhead, directoryEndBytes } = fixture.storedBudget;
  const paths = ["catalog.json", "meshes/0.glb", "meshes/1.glb"];
  const framing = paths.reduce((total, path) => total + browserRecordOverhead + 2 * path.length, directoryEndBytes);
  const remaining = streamedArchiveBytes - meshBytes - framing - 2;
  const ref = (size: number) => "semio-blob:" + "a".repeat(64) + ":" + size + "b";
  const make = (one: number, two: number) => JSON.stringify({
    version: 1, revision: fixture.valid.revision,
    entries: [{ path: paths[0], text: "{}" }, { path: paths[1], reference: ref(one) }, { path: paths[2], reference: ref(two) }],
  });
  const accepted = decodeRetainedZipPlan(make(meshBytes, remaining));
  expect(accepted.archiveBytes).toBe(streamedArchiveBytes);
  expect(accepted.entries[1]!.size).toBe(meshBytes);
  expect(() => decodeRetainedZipPlan(make(meshBytes, remaining + 1))).toThrow("retained-zip.extent");
  expect(() => decodeRetainedZipPlan(make(meshBytes + 1, 1))).toThrow("retained-zip.member-size");
});
