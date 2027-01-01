import { describe, expect, it, vi } from "vitest";
import source from "./🔣️.json";
import { createWorldImageStore } from "../🟦️.ts";

describe("image leases", () => {
  it("shares a texture while leased and releases it after the last owner", async () => {
    let loads = 0;
    const store = createWorldImageStore(async () => { loads++; return { width: 1, height: 1 }; }, sweep => sweep());
    const first = store.acquire(source, { srgb: true, channel: 0 });
    const second = store.acquire(source, { srgb: true, channel: 0 });
    expect(first.texture).toBe(second.texture);
    await new Promise<void>((resolve, reject) => first.whenReady(error => error ? reject(error) : resolve()));
    expect(loads).toBe(1);
    let disposed = 0;
    first.texture.addEventListener("dispose", () => disposed++);
    first.release();
    expect(disposed).toBe(0);
    second.release();
    expect(disposed).toBe(1);
    const next = store.acquire(source, { srgb: true, channel: 0 });
    expect(next.texture).not.toBe(first.texture);
    next.release();
  });
});

it("retires only the released lease's pending callbacks", async () => {
  let finish!: (image: TexImageSource) => void; const decoding = new Promise<TexImageSource>(resolve => { finish = resolve; });
  const store = createWorldImageStore(() => decoding, sweep => sweep());
  const old = store.acquire(source, { srgb: true, channel: 0 }), active = store.acquire(source, { srgb: true, channel: 0 });
  const stale = vi.fn(), current = vi.fn(); old.whenReady(stale); active.whenReady(current); old.release(); old.whenReady(stale);
  finish({ width: 1, height: 1 } as TexImageSource); await Promise.resolve(); await Promise.resolve();
  expect(stale).not.toHaveBeenCalled(); expect(current).toHaveBeenCalledOnce(); active.release();
});

it("retires failed and superseded decode listeners without closing a replacement image", async () => {
  const pending: { resolve: (value: TexImageSource) => void; reject: (error: Error) => void }[] = [];
  const store = createWorldImageStore(() => new Promise<TexImageSource>((resolve, reject) => pending.push({ resolve, reject })), sweep => sweep());
  const stale = vi.fn(), live = vi.fn(), closeOld = vi.fn(), closeNew = vi.fn();
  const first = store.acquire(source, { srgb: true, channel: 0 }); first.whenReady(stale); first.release();
  const second = store.acquire(source, { srgb: true, channel: 0 }); second.whenReady(live);
  pending[0]!.resolve({ width: 1, height: 1, close: closeOld } as unknown as TexImageSource);
  pending[1]!.resolve({ width: 1, height: 1, close: closeNew } as unknown as TexImageSource);
  await Promise.resolve(); await Promise.resolve();
  expect(stale).not.toHaveBeenCalled(); expect(live).toHaveBeenCalledOnce(); expect(closeOld).toHaveBeenCalledOnce(); expect(closeNew).not.toHaveBeenCalled();
  second.release(); expect(closeNew).toHaveBeenCalledOnce();
  const failed = store.acquire(source, { srgb: true, channel: 0 }), next = store.acquire(source, { srgb: true, channel: 0 });
  const removed = vi.fn(), failure = vi.fn(); failed.whenReady(removed); next.whenReady(failure); failed.release(); pending[2]!.reject(new Error("decode refused"));
  await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
  expect(removed).not.toHaveBeenCalled(); expect(failure).toHaveBeenCalledWith("decode refused"); next.release();
});

it("retires only the affected viewport's uploads and keeps the shared decoded picture", async () => {
  const close = vi.fn();
  const decode = vi.fn(async () => ({ width: 1, height: 1, close }));
  const store = createWorldImageStore(decode, sweep => sweep());
  const firstView = store.forViewport();
  const secondView = store.forViewport();
  const variant = { srgb: true, channel: 0 };
  const first = firstView.acquire(source, variant);
  const alsoFirst = firstView.acquire(source, variant);
  const second = secondView.acquire(source, variant);
  await new Promise<void>((resolve, reject) => first.whenReady(error => error ? reject(error) : resolve()));
  expect(first.texture).toBe(alsoFirst.texture);
  expect(first.texture).not.toBe(second.texture);
  expect(first.texture.source).toBe(second.texture.source);
  expect(decode).toHaveBeenCalledOnce();

  const firstGpu = vi.fn(), secondGpu = vi.fn();
  first.texture.addEventListener("dispose", firstGpu);
  second.texture.addEventListener("dispose", secondGpu);
  firstView.retireGpu();
  expect(firstGpu).toHaveBeenCalledOnce();
  expect(secondGpu).not.toHaveBeenCalled();
  expect(close).not.toHaveBeenCalled();
  const after = firstView.acquire(source, variant);
  expect(after.texture).toBe(first.texture);
  expect(decode).toHaveBeenCalledOnce();
  first.release();
  alsoFirst.release();
  after.release();
  expect(firstGpu).toHaveBeenCalledTimes(2);
  firstView.retireGpu();
  expect(firstGpu).toHaveBeenCalledTimes(2);
  expect(close).not.toHaveBeenCalled();
  second.release();
  expect(secondGpu).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledOnce();
});


it("a failed shared picture can be retried without retiring another viewport's lease", async () => {
  const close = vi.fn();
  const decode = vi.fn().mockRejectedValueOnce(new Error("temporary")).mockResolvedValueOnce({ width: 1, height: 1, close });
  const sweeps: (() => void)[] = [];
  const store = createWorldImageStore(decode, sweep => sweeps.push(sweep));
  const firstView = store.forViewport(), secondView = store.forViewport();
  const variant = { srgb: true, channel: 0 };
  const first = firstView.acquire(source, variant), other = secondView.acquire(source, variant);
  expect(await new Promise(resolve => first.whenReady(resolve))).toBe("temporary");
  const retired = vi.fn(), retained = vi.fn();
  first.texture.addEventListener("dispose", retired);
  other.texture.addEventListener("dispose", retained);
  const retry = firstView.acquire(source, variant, true);
  expect(await new Promise(resolve => retry.whenReady(resolve))).toBeUndefined();
  expect(decode).toHaveBeenCalledTimes(2);
  first.release();
  sweeps.splice(0).forEach(sweep => sweep());
  expect(retired).toHaveBeenCalledOnce();
  expect(retained).not.toHaveBeenCalled();
  expect(close).not.toHaveBeenCalled();
  other.release();
  sweeps.splice(0).forEach(sweep => sweep());
  expect(retained).toHaveBeenCalledOnce();
  expect(close).not.toHaveBeenCalled();
  retry.release();
  sweeps.splice(0).forEach(sweep => sweep());
  expect(close).toHaveBeenCalledOnce();
});
