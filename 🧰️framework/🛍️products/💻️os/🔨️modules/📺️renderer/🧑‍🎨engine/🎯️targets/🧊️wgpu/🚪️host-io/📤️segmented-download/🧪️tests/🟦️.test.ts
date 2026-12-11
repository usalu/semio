import { describe, expect, it } from "vitest";
import { createWgpuSegmentedDownloadDoor } from "../🟦️.ts";

describe("WGPU segmented download door", () => {
  it("delivers ordered chunks and retires its page-owned stream", async () => {
    const received: number[] = [];
    let closed = 0;
    const door = createWgpuSegmentedDownloadDoor(async () => ({ write: async chunk => { received.push(...chunk); }, close: async () => { closed++; }, abort: async () => {} }));
    const token = await door.begin("a.svg", "image/svg+xml");
    await door.write(token, new Uint8Array([1, 2]));
    await door.write(token, new Uint8Array([3]));
    await door.close(token);
    expect(received).toEqual([1, 2, 3]);
    expect(closed).toBe(1);
    await expect(door.write(token, new Uint8Array([4]))).rejects.toThrow("retired");
  });

  it("bounds active streams and explicitly aborts them", async () => {
    let aborted = 0;
    const door = createWgpuSegmentedDownloadDoor(async () => ({ write: async () => {}, close: async () => {}, abort: async () => { aborted++; } }));
    const tokens = await Promise.all(Array.from({ length: 4 }, () => door.begin("a", "text/plain")));
    await expect(door.begin("b", "text/plain")).rejects.toThrow("capacity");
    await Promise.all(tokens.map(token => door.abort(token)));
    expect(aborted).toBe(4);
  });
});

it.each(["idle", "opening", "writing"] as const)("retires a page-owned stream while %s", async phase => {
  let resume = () => {};
  const paused = new Promise<void>(resolve => { resume = resolve; });
  const calls: string[] = [];
  const door = createWgpuSegmentedDownloadDoor(async () => {
    if (phase === "opening") await paused;
    return {
      write: async () => { if (phase === "writing") await paused; calls.push("write"); },
      close: async () => { calls.push("close"); },
      abort: async () => { calls.push("abort"); },
    };
  });
  const opening = door.begin("a.svg", "image/svg+xml");
  const token = phase === "opening" ? undefined : await opening;
  const writing = phase === "writing" ? door.write(token!, new Uint8Array([1])) : undefined;
  const retiring = door.dispose();
  expect(door.dispose()).toBe(retiring);
  await expect(door.begin("other.svg", "image/svg+xml")).rejects.toThrow("retired");
  resume();
  if (phase === "opening") await expect(opening).rejects.toThrow("retired");
  await writing;
  await retiring;
  expect(calls).toEqual(phase === "writing" ? ["write", "abort"] : ["abort"]);
});
