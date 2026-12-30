import { BroadcastChannel as NativePort } from "node:worker_threads";
import { expect, test } from "bun:test";
import { sum } from "lodash";
import { trackBootDownload } from "../../../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";
import cases from "./boot-download-lease-dec29.json" with { type: "json" };

for (const row of cases) test(row.name, async () => {
  const closeReason = new Error("cancel boot");
  const sourceError = new Error("body interrupted");
  let next = 0, cancels = 0, opened = 0, closed = 0;
  let cancelReason: unknown;
  const notices: (number | string)[] = [];
  class CountingPort extends NativePort {
    constructor(name: string) { super(name); opened++; }
    postMessage(data: { url: string; loaded?: number; failed?: boolean }) {
      expect(data.url).toBe(row.name);
      notices.push(data.loaded ?? "failed");
      return super.postMessage(data);
    }
    close() { closed++; super.close(); }
  }
  const previous = globalThis.BroadcastChannel;
  globalThis.BroadcastChannel = CountingPort as unknown as typeof BroadcastChannel;
  try {
    const source = new ReadableStream<Uint8Array>({
      pull(controller) {
        if (row.mode === "error" && next === 1) controller.error(sourceError);
        else if (next === row.chunkBytes.length) controller.close();
        else controller.enqueue(new Uint8Array(row.chunkBytes[next++]!));
      },
      cancel(reason) { cancels++; cancelReason = reason; },
    }, { highWaterMark: 0 });
    const tracked = await trackBootDownload(row.name, new Response(source), "boot-download-lease-dec29");
    if (row.mode === "complete") {
      expect((await tracked.arrayBuffer()).byteLength).toBe(sum(row.chunkBytes));
    } else {
      const reader = tracked.body!.getReader();
      expect((await reader.read()).value?.length).toBe(row.chunkBytes[0]);
      if (row.mode === "cancel") await reader.cancel(closeReason);
      else await expect(reader.read()).rejects.toBe(sourceError);
      reader.releaseLock();
    }
    expect(notices).toEqual(row.notices);
    expect(opened).toBe(1);
    expect(closed).toBe(1);
    expect(!source.locked).toBe(row.released);
    expect(cancels).toBe(row.mode === "cancel" ? 1 : 0);
    if (row.mode === "cancel") expect(cancelReason).toBe(closeReason);
  } finally {
    globalThis.BroadcastChannel = previous;
  }
});
