import { describe, expect, it } from "vitest";
import source from "./🔣️.json";
import { createWorldImageStore } from "../🟦️.ts";

describe("image leases", () => {
  it("shares a texture while leased and releases it after the last owner", async () => {
    let loads = 0;
    const store = createWorldImageStore(async () => { loads++; return { width: 1, height: 1 }; });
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
