// @vitest-environment jsdom
//! 🧪️ The isolated clipboard port retains MIME items and never calls the replaced clipboard.
import { Blob as WebBlob } from "node:buffer";
import { expect, it, vi } from "vitest";
import { installRasterMemoryClipboardV1 } from "./raster-clipboard-gate.ts";

it("stores asynchronous PNG and text in memory", async () => {
  const original = Object.getOwnPropertyDescriptor(navigator, "clipboard");
  const systemWrite = vi.fn();
  class Item {
    readonly types: string[];
    constructor(private readonly data: Record<string, Blob | Promise<Blob>>) { this.types = Object.keys(data); }
    async getType(type: string) { return await this.data[type]!; }
  }
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { write: systemWrite, writeText: systemWrite } });
  vi.stubGlobal("ClipboardItem", Item);
  vi.stubGlobal("Blob", WebBlob);
  try {
    installRasterMemoryClipboardV1();
    const item = new Item({ "image/png": Promise.resolve(new Blob([new Uint8Array([137,80,78,71])], { type: "image/png" })), "text/plain": new Blob(["fragment"], { type: "text/plain" }) });
    await navigator.clipboard.write([item as unknown as ClipboardItem]);
    expect((globalThis as any).__rasterMemoryPngWrites).toBe(1);
    expect((await navigator.clipboard.read())[0]!.types).toEqual(["image/png", "text/plain"]);
    expect((await (await navigator.clipboard.read())[0]!.getType("image/png")).size).toBe(4);
    await navigator.clipboard.writeText("lane");
    expect(await navigator.clipboard.readText()).toBe("lane");
    expect(systemWrite).not.toHaveBeenCalled();
  } finally {
    vi.unstubAllGlobals();
    if (original) Object.defineProperty(navigator, "clipboard", original); else Reflect.deleteProperty(navigator, "clipboard");
  }
});
