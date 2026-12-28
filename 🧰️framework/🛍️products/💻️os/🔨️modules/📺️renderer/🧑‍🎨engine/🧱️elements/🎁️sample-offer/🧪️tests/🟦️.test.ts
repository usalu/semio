import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { fetchSampleFilesV1, readSampleManifestV1, sampleOfferWithdrawnV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "../🧫️fixtures/🔣️.json";

const validate = new Ajv({ allErrors: true }).compile(schema);
const samples = readSampleManifestV1(cases.valid);
const bodies: Record<string, number> = { "a.jpg": 3, "b.jpg": 5 };
const request = (async (address: string) => new Response(new Uint8Array(bodies[address]!))) as unknown as typeof fetch;

describe("sample manifest", () => {
  it("is admitted by the schema and the reader alike", () => {
    expect(validate(cases.valid)).toBe(true);
    expect(samples.map((sample) => [sample.id, sample.minutes])).toEqual([["photos", 3]]);
  });
  it("offers a switched-off sample once it is switched on", () => {
    const switched = { ...cases.valid, samples: cases.valid.samples.map((sample) => ({ ...sample, enabled: true })) };
    expect(validate(switched)).toBe(true);
    expect(readSampleManifestV1(switched).map((sample) => sample.action)).toEqual(["importFrames", "importModel"]);
  });
  it.each(cases.invalid)("is refused by both: $name", ({ manifest }) => {
    expect(validate(manifest)).toBe(false);
    expect(readSampleManifestV1(manifest)).toEqual([]);
  });
  it("fetches only the chosen files and reports received bytes", async () => {
    const seen: number[] = [];
    const files = await fetchSampleFilesV1(samples[0]!, (path) => path, { signal: new AbortController().signal, progress: (received, total) => seen.push(received / total), request });
    expect(files.map((file) => [file.name, file.type, file.size])).toEqual([["a.jpg", "image/jpeg", 3], ["b.jpg", "image/jpeg", 5]]);
    expect(seen).toEqual([0, 3 / 8, 1]);
  });
  it("stops when cancelled", async () => {
    const abort = new AbortController();
    await expect(fetchSampleFilesV1(samples[0]!, (path) => path, { signal: abort.signal, progress: () => abort.abort(), request })).rejects.toThrow();
  });
  it("never republishes progress from a read completed after cancellation", async () => {
    const abort = new AbortController();
    const seen: number[] = [];
    const body = new ReadableStream<Uint8Array>({
      pull(controller) {
        abort.abort();
        controller.enqueue(Uint8Array.from(cases.cancelDuringRead.bytes));
        controller.close();
      },
    }, { highWaterMark: 0 });
    const request = (async () => new Response(body)) as unknown as typeof fetch;
    await expect(fetchSampleFilesV1(samples[0]!, path => path, { signal: abort.signal, progress: received => seen.push(received), request })).rejects.toMatchObject({ name: "AbortError" });
    expect(seen).toEqual(cases.cancelDuringRead.progress);
  });
  it("refuses a truncated file", async () => {
    await expect(fetchSampleFilesV1(samples[0]!, (path) => path, { signal: new AbortController().signal, progress: () => {}, request: (async () => new Response(new Uint8Array(2))) as unknown as typeof fetch })).rejects.toThrow("sample-file-truncated");
  });
});

describe("the offer goes away once there is work in the document", () => {
  const manifest = { version: 1, samples: [], withdrawnWhen: [{ measure: "streams", holds: "items" }, { measure: "points", holds: "released" }, { measure: "frame", holds: "enabled" }] };
  const rows: readonly [string, Readonly<Record<string, readonly unknown[]>>, boolean][] = [
    ["nothing published", {}, false],
    ["an empty document", { frames: [{ id: "streams", items: [] }, { id: "frame", disabled: true }], model: [{ id: "layers", children: [{ id: "points", pressed: true }] }] }, false],
    ["photos or video", { frames: [{ id: "streams", items: [{ id: "a" }] }] }, true],
    ["a mesh, inside a group", { model: [{ id: "layers", children: [{ id: "points", pressed: false }] }] }, true],
    ["an enabled control", { frames: [{ id: "frame", disabled: false }] }, true],
  ];
  it("by the measures the manifest names", () => {
    for (const [name, measures, gone] of rows) expect([name, sampleOfferWithdrawnV1(manifest, measures)]).toEqual([name, gone]);
  });
  it("never without named measures", () => {
    expect(sampleOfferWithdrawnV1({ version: 1, samples: [] }, rows[2]![1])).toBe(false);
  });
});
