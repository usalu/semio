import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { blake3 } from "@noble/hashes/blake3.js";
import { beginCurrentByteFileReadV1, decodeRetainedByteRangePlan, RETAINED_BYTE_RANGE_ENCODING } from "@semio-tech/framework/browser-bundle/document-query";
import { writeByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { createBufferedDownloadSink } from "../../../../📤️SegmentedDownload/🟦️.ts";
import { deliverRetainedByteRangeV1 } from "./🟦️.ts";
import schema from "../../../../../../../🔌️plugin/🧬️schema/retained-byte-range.json";
import fixture from "../../../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json";

test("the neutral plan checks canonical syntax and validates the precise source extent", () => {
  const oracle = new Ajv2020({ strict: true }).compile(schema);
  expect(fixture.encoding).toBe(RETAINED_BYTE_RANGE_ENCODING);
  expect(oracle(fixture.plan)).toBe(true);
  expect(decodeRetainedByteRangePlan(JSON.stringify(fixture.plan))).toMatchObject(fixture.expected);
  for (const patch of fixture.invalid) {
    const plan = { ...fixture.plan, ...patch };
    expect(() => decodeRetainedByteRangePlan(JSON.stringify(plan))).toThrow("retained-byte-range.invalid-plan");
  }
  expect(() => decodeRetainedByteRangePlan(JSON.stringify({ ...fixture.plan, unbound: true }))).toThrow("retained-byte-range.invalid-plan");
});

const { delivery: law } = fixture;
const source = Buffer.from(Array.from({ length: law.sourceBytes }, (_, i) => (i * 13 + Math.floor(i / 251)) % 256));

async function delivery(failure?: "changed" | "cancelled", interval: Pick<typeof law, "from" | "length"> = law) {
  const blobs = new Map<string, Uint8Array>();
  const reference = await writeByteFile(source.length, async (from, to) => source.subarray(from, to), async batch => {
    for (const { hash, bytes } of batch) {
      expect(hash).toBe(Buffer.from(blake3(bytes)).toString("hex"));
      blobs.set(hash, new Uint8Array(bytes));
    }
  });
  const url = `semio-blob:${reference.root}:${reference.byteSize}b`;
  const plan = { ...fixture.plan, url, offset: String(interval.from), length: String(interval.length) };
  const cancel = new AbortController();
  const control = { signal: cancel.signal, active: () => true };
  const windows: number[] = [], progress: number[] = [];
  const loads = new Map<string, number>();
  let blob: Blob | undefined, aborted = false, writes = 0;
  const read = await beginCurrentByteFileReadV1(async path => JSON.stringify({
    version: 1, generation: "2", incarnation: "4",
    revision: failure === "changed" && writes === 3 ? "0".repeat(64) : plan.revision,
    references: path === "identity" ? [] : [url.slice("semio-blob:".length)],
  }), async hash => {
    loads.set(hash, (loads.get(hash) ?? 0) + 1);
    return blobs.get(hash)?.slice();
  }, control, plan.revision);
  const completed = deliverRetainedByteRangeV1("source.sbrep", "application/octet-stream", JSON.stringify(plan), {
    ...control, progress: done => progress.push(done), beginRead: async () => read,
    sinkFactory: async (name, type) => {
      const sink = createBufferedDownloadSink(name, type, (name, value) => {
        expect(name).toBe("source.sbrep");
        blob = value;
      });
      return {
        ...sink, write: async bytes => {
          windows.push(bytes.byteLength);
          await sink.write(bytes);
          if (++writes === 1 && failure === "cancelled") cancel.abort();
        },
        abort: async reason => { aborted = true; await sink.abort(reason); },
      };
    },
  });
  return { completed, windows, progress, loads, root: reference.root, blob: () => blob, aborted: () => aborted };
}

test("downloads the exact bytes in order, writing bounded steps and reporting exact progress", async () => {
  const state = await delivery();
  expect(await state.completed).toBe(law.length);
  expect(state.windows).toEqual(law.windows);
  expect(state.progress).toEqual(law.progress);
  expect([...state.loads].filter(([hash]) => hash !== state.root).map(([, count]) => count)).toEqual(law.leafReads);
  expect(Buffer.from(await state.blob()!.arrayBuffer())).toEqual(source.subarray(law.from, law.from + law.length));
  expect(state.aborted()).toBe(false);
});

test("keeps a sub-window interval across a chunk boundary in one request", async () => {
  const interval = law.boundary;
  const state = await delivery(undefined, interval);
  expect(await state.completed).toBe(interval.length);
  expect(state.windows).toEqual(interval.windows);
  expect(state.progress).toEqual(interval.progress);
  expect([...state.loads].filter(([hash]) => hash !== state.root).map(([, count]) => count)).toEqual(interval.leafReads);
  expect(Buffer.from(await state.blob()!.arrayBuffer())).toEqual(source.subarray(interval.from, interval.from + interval.length));
});

test("discards the file if the current reference changes at close or the user cancels", async () => {
  for (const failure of ["changed", "cancelled"] as const) {
    const state = await delivery(failure);
    await expect(state.completed).rejects.toThrow();
    expect(state.blob()).toBeUndefined();
    expect(state.aborted()).toBe(true);
    expect(state.windows.length).toBe(failure === "changed" ? 3 : 1);
  }
});
