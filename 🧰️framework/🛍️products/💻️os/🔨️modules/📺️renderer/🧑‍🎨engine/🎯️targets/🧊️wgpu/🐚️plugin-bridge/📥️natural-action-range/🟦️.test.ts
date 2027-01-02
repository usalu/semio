import { expect, test } from "vitest";
import { slice } from "lodash";
import fixture from "./fixture.json";
import { withWgpuPickedNaturalSourceV1 } from "./🟦️.ts";

const bytes = Uint8Array.from(fixture.bytes);

test("range slices match the platform Blob oracle and release once", async () => {
  const calls: string[] = [];
  const range = { size: bytes.length, read: async (start: number, end: number) => { calls.push(`read:${start}:${end}`); return bytes.slice(start, end); }, release: async () => { calls.push("release"); } };
  await withWgpuPickedNaturalSourceV1(range, () => false, async file => {
    const oracle = new Blob([bytes]);
    for (const [start, end] of fixture.ranges) {
      const actual = new Uint8Array(await file.slice(start!, end!).arrayBuffer());
      expect(actual).toEqual(new Uint8Array(await oracle.slice(start, end).arrayBuffer()));
      expect(Array.from(actual)).toEqual(slice(fixture.bytes, start, end));
    }
  });
  expect(calls.at(-1)).toBe("release");
  expect(calls.filter(call => call === "release")).toHaveLength(1);
});

test("invalid and short ranges fail and custody is released", async () => {
  for (const slice of [[-1, 1], [0, bytes.length + 1], [0, 1_048_577], [1, 0], [0.5, 1]]) {
    let released = 0;
    await expect(withWgpuPickedNaturalSourceV1({ size: 2_000_000, read: async () => new Uint8Array(), release: async () => { released++; } }, () => false, async file => { await file.slice(slice[0]!, slice[1]!).arrayBuffer(); })).rejects.toThrow();
    expect(released).toBe(1);
  }
  await expect(withWgpuPickedNaturalSourceV1({ size: 2, read: async () => Uint8Array.of(1), release: async () => {} }, () => false, async file => { await file.slice(0, 2).arrayBuffer(); })).rejects.toThrow();
});

test("cancellation aborts promptly and waits for an outstanding read before release", async () => {
  let finish!: (value: Uint8Array) => void;
  let entered!: () => void;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const pending = new Promise<Uint8Array>(resolve => { finish = resolve; });
  let cancelled = false;
  let released = false;
  const operation = withWgpuPickedNaturalSourceV1({ size: 1, read: async () => { entered(); return pending; }, release: async () => { released = true; } }, () => cancelled, async (file, signal) => {
    const read = file.slice(0, 1).arrayBuffer();
    await new Promise<void>(resolve => signal.addEventListener("abort", () => resolve(), { once: true }));
    void read.catch(() => {});
    signal.throwIfAborted();
  });
  await started;
  cancelled = true;
  await new Promise(resolve => setTimeout(resolve, 40));
  expect(released).toBe(false);
  finish(Uint8Array.of(1));
  await expect(operation).rejects.toMatchObject({ name: "AbortError" });
  expect(released).toBe(true);
});

test("sender failures survive cleanup", async () => {
  const failure = new Error("natural-source.unconfirmed-retirement");
  let released = 0;
  await expect(withWgpuPickedNaturalSourceV1({ size: 1, read: async () => Uint8Array.of(1), release: async () => { released++; } }, () => false, async () => { throw failure; })).rejects.toBe(failure);
  expect(released).toBe(1);
});

test("release failures propagate and a retained file cannot read after retirement", async () => {
  const failure = new Error("release failed");
  await expect(withWgpuPickedNaturalSourceV1({ size: 1, read: async () => Uint8Array.of(1), release: async () => { throw failure; } }, () => false, async () => {})).rejects.toBe(failure);
  let retained!: { slice: (start: number, end: number) => Pick<Blob, "arrayBuffer"> };
  let reads = 0;
  await withWgpuPickedNaturalSourceV1({ size: 1, read: async () => { reads++; return Uint8Array.of(1); }, release: async () => {} }, () => false, async file => { retained = file; });
  await expect(retained.slice(0, 1).arrayBuffer()).rejects.toMatchObject({ name: "AbortError" });
  expect(reads).toBe(0);
});
