import { expect, test } from "bun:test";
import { drainTypedDownload, drainSegmentedMediaExport, TypedDownloadRetirementOwner } from "./renderer.ts";
import cases from "./oracle.json";

const origin = { receiver: 1, operation: 1n, generation: 1n, sequence: 1, attempt: 1 };
async function drain(pages: Uint8Array[], typed: boolean) {
  let index = 0, reads = 0, aborts = 0, closes = 0;
  const output: number[] = [];
  const sinkFactory = async () => ({ write: async (bytes: Uint8Array) => { output.push(...bytes); }, close: async () => { closes++; }, abort: async () => { aborts++; } });
  const read = async () => { reads++; return pages[index++]; };
  let error: unknown;
  try {
    if (typed) await drainTypedDownload("a", "text/plain", "base64", origin, { read: async () => { const page = await read(); return page ? { tag: "chunks", val: [page] } : { tag: "complete" }; }, retire: async () => "accepted", drive: async () => {} }, new TypedDownloadRetirementOwner(), { sinkFactory });
    else await drainSegmentedMediaExport("a", "text/plain", "1", "semio-segmented-handle-v1:base64", read, { sinkFactory });
  } catch (caught) { error = caught; }
  return { output, reads, aborts, closes, error };
}

for (const typed of [false, true]) test(`Python base64 oracle and split boundaries: ${typed}`, async () => {
  for (const fixture of cases) for (const width of [1, 2, 3, 4, 7, 4095, 4096]) {
    const bytes = new TextEncoder().encode(fixture.encoded);
    const pages = Array.from({ length: Math.ceil(bytes.length / width) }, (_, i) => bytes.slice(i * width, (i + 1) * width));
    const result = await drain(pages, typed);
    expect(result.error).toBeUndefined();
    expect(Buffer.from(result.output).toString("hex")).toBe(fixture.hex);
    expect([result.aborts, result.closes]).toEqual([0, 1]);
  }
});

test("typed rejects non-ASCII in the tail before another read or write", async () => {
  const result = await drain([Uint8Array.of(89, 87, 74, 106, 255), Uint8Array.of(65)], true);
  expect(String(result.error)).toContain("segmented-download-base64-invalid");
  expect([result.reads, result.output.length, result.aborts, result.closes]).toEqual([1, 0, 1, 0]);
});

for (const typed of [false, true]) test(`invalid grammar is refused: ${typed}`, async () => {
  for (const parts of [["YQ==", "AAAA"], ["YQ=", "A"], ["YQ==\n"], ["A"], ["AA=A"]]) {
    const result = await drain(parts.map(value => new TextEncoder().encode(value)), typed);
    expect(String(result.error)).toContain("segmented-download-base64-invalid");
    expect([result.aborts, result.closes]).toEqual([1, 0]);
  }
});

for (const typed of [false, true]) test(`existing nonzero pad-bit acceptance is preserved: ${typed}`, async () => {
  for (const [encoded, hex] of [["YR==", "61"], ["YWJ=", "6162"]]) {
    const result = await drain([...encoded].map(value => new TextEncoder().encode(value)), typed);
    expect(result.error).toBeUndefined();
    expect(Buffer.from(result.output).toString("hex")).toBe(hex);
  }
});
