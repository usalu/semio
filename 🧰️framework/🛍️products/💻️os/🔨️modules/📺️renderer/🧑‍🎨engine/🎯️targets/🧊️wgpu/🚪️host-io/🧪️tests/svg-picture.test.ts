import { afterEach, describe, expect, it, vi } from "vitest";
import { JSDOM } from "jsdom";
import fixture from "./svg-picture-host.json";
import { createWgpuPageHostIo } from "../🟦️.ts";
import { createWgpuPickedFiles } from "../../🛬️picked-files/🟦️.ts";

const selections = vi.hoisted(() => ({ files: [] as File[] }));
vi.mock("../../../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async original => ({ ...(await original<object>()), requestFileSelectionV1: async () => selections.files }));
afterEach(() => vi.unstubAllGlobals());

describe("WGPU scoped SVG picture host door", () => {
  for (const row of fixture.cases) it(row.id, async () => {
    const dom = new JSDOM(""); vi.stubGlobal("DOMParser", dom.window.DOMParser); vi.stubGlobal("XMLSerializer", dom.window.XMLSerializer);
    const url = vi.fn(() => "blob:isolated"); vi.stubGlobal("URL", { createObjectURL: url, revokeObjectURL: vi.fn() });
    vi.stubGlobal("Image", class { src = ""; decoding = ""; async decode() {} });
    vi.stubGlobal("OffscreenCanvas", class { getContext() { return { drawImage() {} }; } async convertToBlob() { return new Blob(["png"], { type: "image/png" }); } });
    const svg = row.input === "simple" ? '<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="2" height="1"/></svg>' : '<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.invalid/x"/></svg>';
    const source = new File([svg], "sample.svg", { type: "image/svg+xml" });
    const files = createWgpuPickedFiles(); const token = files.hold(source).token; selections.files = [source];
    const io = createWgpuPageHostIo(files); const signal = new AbortController().signal;
    const request = { op: row.operation, token, accept: fixture.accept, multiple: false, readAs: "dataUrl", maxFileBytes: fixture.maximumBytes, ...(row.capability === null ? {} : { vectorPictureMaxPixels: row.capability }) };
    const answer = JSON.parse(await io(JSON.stringify(request), null, signal));
    if (row.outcome === "unsupported") { expect(answer.refusal.notice).toBe("import-svg-unsupported"); expect(url).not.toHaveBeenCalled(); }
    else if (row.outcome === "original") { expect(answer[0].name).toBe("sample.svg"); expect(answer[0].contents).toContain("image/svg+xml"); expect(url).not.toHaveBeenCalled(); }
    else { expect(answer[0].name).toBe("sample.png"); expect(answer[0].contents).toMatch(/^data:image\/png;base64,/u); expect(url).toHaveBeenCalledOnce(); }
  });

  it("rejects malformed capability values without taking the held file", async () => {
    const files = createWgpuPickedFiles(); const token = files.hold(new File(["x"], "sample.svg", { type: "image/svg+xml" })).token;
    const io = createWgpuPageHostIo(files);
    await expect(io(JSON.stringify({ op: "import-held-file", token, readAs: "text", maxFileBytes: 64, vectorPictureMaxPixels: true }), null)).rejects.toThrow("invalid-vector-picture-capability");
    expect(await files.read(token, 0, 1)).toEqual(new Uint8Array([120]));
  });

  it("preserves bitmap bytes with or without the SVG capability", async () => {
    const files = createWgpuPickedFiles(); const bytes = new Uint8Array([255,216,255,0,1,2]);
    const source = new File([bytes], "photo.jpg", { type: "image/jpeg" });
    const io = createWgpuPageHostIo(files);
    const read = async (capability?: number) => JSON.parse(await io(JSON.stringify({ op: "import-held-file", token: files.hold(source).token, readAs: "dataUrl", maxFileBytes: 64, accept: "image/jpeg", ...(capability === undefined ? {} : { vectorPictureMaxPixels: capability }) }), null));
    expect(await read(100)).toEqual(await read());
  });

  it("propagates cancellation and closes the temporary SVG URL", async () => {
    const dom = new JSDOM(""); vi.stubGlobal("DOMParser", dom.window.DOMParser); vi.stubGlobal("XMLSerializer", dom.window.XMLSerializer);
    const revoke = vi.fn(); vi.stubGlobal("URL", { createObjectURL: () => "blob:isolated", revokeObjectURL: revoke });
    const cancel = new AbortController(); vi.stubGlobal("Image", class { src = ""; decoding = ""; async decode() { cancel.abort(); } });
    const files = createWgpuPickedFiles(); const token = files.hold(new File(['<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>'], "shape.svg", { type: "image/svg+xml" })).token;
    const request = { op: "import-held-file", token, maxFileBytes: 4096, readAs: "dataUrl", vectorPictureMaxPixels: 100 };
    await expect(createWgpuPageHostIo(files)(JSON.stringify(request), null, cancel.signal)).rejects.toMatchObject({ name: "AbortError" });
    expect(revoke).toHaveBeenCalledOnce(); await expect(files.read(token, 0, 1)).rejects.toThrow("unknown-token");
  });
});
