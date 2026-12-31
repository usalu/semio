import { afterEach, expect, it, vi } from "vitest";
import { attachWgpuDownloadDelivery, settleWgpuDownloadDelivery } from "../../../🎞️frame-worker/📤️segmented-download/🟦️.ts";
import type { WgpuPluginHandle } from "../../../🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";
import { createWgpuPageHostIo } from "../../🟦️.ts";
import fixture from "./delivery.json";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it("delivers only the closed stream and retires the other on unmount", async () => {
  const files: Blob[] = [];
  const names: string[] = [];
  vi.stubGlobal("URL", class extends URL {
    static createObjectURL(blob: Blob) { files.push(blob); return "blob:test"; }
    static revokeObjectURL() {}
  });
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) { names.push(this.download); });
  const door = createWgpuPageHostIo();
  const send = (op: string, token?: number, bytes?: number[]) => door(JSON.stringify({ op: "segmented-download-" + op, token, filename: fixture.filename, mimeType: fixture.mimeType }), bytes ? Uint8Array.from(bytes) : null);
  const a = Number(await send("begin"));
  const b = Number(await send("begin"));
  expect(a).not.toEqual(b);
  for (const chunk of fixture.chunks) await send("write", a, chunk);
  await send("write", b, fixture.chunks[0]);
  await send("close", a);
  await door.dispose();
  await expect(send("close", b)).rejects.toThrow("retired");
  expect(names).toEqual([fixture.filename]);
  expect(files[0]!.type).toBe(fixture.mimeType);
  const text = await new Promise(resolve => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result);
    reader.readAsText(files[0]!);
  });
  expect(text).toBe(fixture.text);
});

const worker = vi.hoisted(() => ({ send: vi.fn(), fault: vi.fn(), abort: new AbortController() }));
vi.mock("../../../🎞️frame-worker/📦️assets-and-host-io/🟦️.ts", () => ({ requestHostIo: worker.send }));
vi.mock("../../../🎞️frame-worker/🧵️state/🟦️.ts", () => ({ bootAbort: worker.abort }));
vi.mock("../../../🎞️frame-worker/🧯️close-and-fault/🟦️.ts", () => ({ requestFault: worker.fault }));

it("releases a producer when the page rejects a partial file", async () => {
  const operation = 9007199254740993n;
  const retire = vi.fn(async () => {});
  const download = { operation, effect: { tag: "download-media-export", val: { ...fixture, data: String(operation), encoding: "semio-segmented-handle-v1:identity" } } };
  let ready!: (instance: number) => void;
  const handle = {
    subscribeWgpuDownloads: (notify: typeof ready) => { ready = notify; return () => {}; },
    takeWgpuDownloads: () => [download],
    takeSegmentedDownloadChunk: async () => Uint8Array.from(fixture.chunks[0]!),
    retireSegmentedDownload: retire,
  } as unknown as WgpuPluginHandle;
  worker.send.mockResolvedValueOnce("1").mockRejectedValueOnce(new Error("write failed")).mockResolvedValueOnce("");
  attachWgpuDownloadDelivery(handle);
  ready(4);
  await settleWgpuDownloadDelivery();
  expect(retire).toHaveBeenCalledWith(4, operation);
  expect(worker.fault).toHaveBeenCalledWith("wgpu-download-failed", "write failed");
});
