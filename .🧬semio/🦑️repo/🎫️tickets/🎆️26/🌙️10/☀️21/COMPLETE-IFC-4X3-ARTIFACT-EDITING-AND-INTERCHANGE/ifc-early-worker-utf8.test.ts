import { expect, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import cases from "./ifc-early-worker-utf8-cases.json";
import schema from "./ifc-early-worker-utf8.schema.json";

const prototype = resolve(process.env.IFC_EDITION_SOURCE_WORKER!);
const { createBlankIfc } = await import(resolve(prototype, "edition.ts"));
const worker = globalThis as unknown as {
  postMessage: (data: { kind: string; phase?: string; encoding?: boolean; preview?: unknown }) => void;
  onmessage: (event: { data: unknown }) => Promise<void>;
};
await import(resolve(prototype, "edition-worker.ts"));
const { readIfcUtf8 } = await import(resolve(prototype, "..", "🚪️io", "control.ts"));

test("worker decode fixtures follow the portable contract", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
});

for (const row of cases) test(row.edition + " " + row.encoding, async () => {
  const prior = worker.postMessage;
  const messages: Parameters<typeof prior>[0][] = [];
  worker.postMessage = message => messages.push(message);
  try {
    const [header, data] = createBlankIfc(row.edition, new Date("2026-01-01T00:00:00Z")).split("DATA;");
    const content = row.encoding === "valid" ? "ü" : Uint8Array.of(0xc3, 0x28);
    const original = new Blob([header!, "DATA;/*", "x".repeat(row.padding), content, "*/", data!]);
    let streamReads = 0, textReads = 0;
    const stream = original.stream.bind(original), text = original.text.bind(original);
    Object.defineProperties(original, {
      stream: { value: () => { streamReads++; return stream(); } },
      text: { value: () => { textReads++; return text(); } },
    });
    await worker.onmessage({ data: { kind: "open", edition: row.edition, source: original, preview: true, replay: [] } });
    expect(streamReads).toBe(row.streamReads);
    expect(textReads).toBe(row.textReads);
    const final = messages.at(-1);
    expect(final?.encoding ? "encoding-error" : final?.kind).toBe(row.terminal);
    if (row.encoding === "valid") expect(final?.preview).toBeDefined();
    expect(messages.some(message => message.kind === "progress" && message.phase === "read")).toBe(true);
  } finally { worker.postMessage = prior; }
});

test("one oversized stream packet still yields at bounded UTF-8 boundaries", async () => {
  const size = 256 * 1024;
  const value = "x".repeat(size - 1) + "𐀀" + "z".repeat(size);
  const bytes = new TextEncoder().encode(value);
  const stream = new ReadableStream<Uint8Array>({
    start(controller) { controller.enqueue(bytes); controller.close(); },
  });
  const positions: number[] = [];
  const decoded = await readIfcUtf8(stream, bytes.byteLength, {
    progress: ({ completed }: { completed: number }) => positions.push(completed),
  });
  expect(decoded).toBe(value);
  expect(positions).toEqual([0, size, 2 * size]);
  expect(stream.locked).toBe(false);
});

test("abort stops consuming a large active stream and releases its reader", async () => {
  const size = 256 * 1024;
  const cancellation = new AbortController();
  const part = new Uint8Array(2 * size);
  let cancelled = 0;
  const stream = new ReadableStream<Uint8Array>({
    pull(controller) { controller.enqueue(part); },
    cancel() { cancelled++; },
  });
  await expect(readIfcUtf8(stream, 0, {
    signal: cancellation.signal,
    progress: ({ completed }: { completed: number }) => { if (completed) cancellation.abort(); },
  })).rejects.toThrow("Exchange cancelled");
  expect(cancelled).toBe(1);
  expect(stream.locked).toBe(false);
});

