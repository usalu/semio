import { Blob } from "node:buffer";
import { expect, it } from "vitest";
import law from "./original-text-source.json";
import { sendOriginalMedia, type OriginalMediaFrame } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts";
import { openOriginalTextSource, type OriginalTextSource } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-text-source.ts";

const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "note", baseRevision: "3".repeat(64) };

/** 🧾️ A captured text goes out as production sends it: measured into a media source first, then paged. */
const sendText = async (to: Parameters<typeof sendOriginalMedia>[0], input: OriginalTextSource, maximum: number, sink: Parameters<typeof sendOriginalMedia>[3], control: Parameters<typeof sendOriginalMedia>[4]) =>
  sendOriginalMedia(to, await openOriginalTextSource(input, maximum, () => control.signal.throwIfAborted()), maximum, sink, control);

it("sends immutable text in bounded pages matching an independent Blob", async () => {
  const cases = law.cases.map(row => "a".repeat(row.prefixLength ?? 0) + row.text);
  cases.push(JSON.stringify({ ...law.evidence, samples: Array.from({ length: law.sampleCount }, () => law.sample) }));
  for (const text of cases) {
    const oracle = new Blob([text]);
    const frames: OriginalMediaFrame[] = [];
    const chunks: Uint8Array[] = [];
    const progress: number[] = [];
    await sendText(loan, { kind: "text", name: "draft.json", type: "application/json", text }, oracle.size, async (frame, bytes) => {
      frames.push(frame);
      if (frame.kind === "page") {
        expect(bytes!.length).toBeLessThanOrEqual(4096);
        const start = frame.index * 4096;
        expect(bytes).toEqual(new Uint8Array(await oracle.slice(start, start + frame.byteLength).arrayBuffer()));
        chunks.push(bytes!);
      }
    }, { signal: new AbortController().signal, current: () => true, progress: done => progress.push(done) });
    expect(frames[0]).toMatchObject({ kind: "begin", byteLength: oracle.size });
    expect(frames.at(-1)?.kind).toBe("complete");
    expect(progress.at(-1)).toBe(oracle.size);
    expect(chunks.reduce((sum, chunk) => sum + chunk.length, 0)).toBe(oracle.size);
  }
});

it("stops a text source on cancellation and keeps its advertised bound", async () => {
  const controller = new AbortController();
  const frames: string[] = [];
  const text = "ä".repeat(6000);
  await expect(sendText(loan, { kind: "text", name: "draft.json", type: "application/json", text }, 12000, async frame => {
    frames.push(frame.kind);
    if (frame.kind === "page") controller.abort();
  }, { signal: controller.signal, current: () => true, progress: () => {} })).rejects.toMatchObject({ name: "AbortError" });
  expect(frames).toEqual(["begin", "page", "cancel"]);
  const seen: string[] = [];
  await expect(sendText(loan, { kind: "text", name: "draft.json", type: "application/json", text }, 11999, async frame => { seen.push(frame.kind); }, { signal: new AbortController().signal, current: () => true, progress: () => {} })).rejects.toThrow();
  expect(seen).toEqual([]);
});

it("can cancel the bounded length scan before any source frame", async () => {
  const controller = new AbortController();
  const frames: string[] = [];
  const running = sendText(loan, { kind: "text", name: "draft.json", type: "application/json", text: "x".repeat(200000) }, 200000, async frame => { frames.push(frame.kind); }, { signal: controller.signal, current: () => true, progress: () => {} });
  controller.abort();
  await expect(running).rejects.toMatchObject({ name: "AbortError" });
  expect(frames).toEqual([]);
});
