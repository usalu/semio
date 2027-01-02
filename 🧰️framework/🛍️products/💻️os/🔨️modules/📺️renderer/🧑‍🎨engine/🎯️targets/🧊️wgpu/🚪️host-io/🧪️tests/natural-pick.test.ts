import { File as NodeFile } from "node:buffer";
import { afterEach, describe, expect, it, vi } from "vitest";
import { JSDOM } from "jsdom";
import fixture from "./natural-pick.json";
import { createWgpuPageHostIo } from "../🟦️.ts";
import { createWgpuPickedFiles, WGPU_PICKED_FILE_CAPACITY } from "../../🛬️picked-files/🟦️.ts";

afterEach(() => vi.unstubAllGlobals());

describe("WGPU natural file picker", () => {
  it("returns each selected file in order and releases its custody", async () => {
    const dom = new JSDOM("");
    vi.stubGlobal("document", dom.window.document);
    const selected = fixture.files.map((file) => new NodeFile([file.contents], file.name, { type: file.mime }));
    const click = vi.spyOn(dom.window.HTMLInputElement.prototype, "click").mockImplementation(function (this: HTMLInputElement) {
      expect(this.multiple).toBe(true);
      expect(this.accept).toBe(fixture.accept);
      Object.defineProperty(this, "files", { value: selected });
      this.dispatchEvent(new dom.window.Event("change"));
    });
    const files = createWgpuPickedFiles();
    const io = createWgpuPageHostIo(files);
    const result = JSON.parse(await io(JSON.stringify({ op: "request-picked-files", accept: fixture.accept }), null));
    expect(result).toEqual(fixture.files.map((file, i) => ({ token: i + 1, name: file.name, size: file.contents.length, mime: selected[i].type })));
    expect(click).toHaveBeenCalledOnce();
    for (const [i, file] of result.entries()) {
      expect(new TextDecoder().decode(await files.read(file.token, 0, file.size))).toBe(fixture.files[i].contents);
      await io(JSON.stringify({ op: "release-picked-file", token: file.token }), null);
      await expect(files.read(file.token, 0, 1)).rejects.toThrow("unknown-token");
    }
  });

  it("returns an empty array when the dialog is cancelled or the request is aborted", async () => {
    const dom = new JSDOM(""); vi.stubGlobal("document", dom.window.document);
    vi.spyOn(dom.window.HTMLInputElement.prototype, "click").mockImplementation(function (this: HTMLInputElement) { this.dispatchEvent(new dom.window.Event("cancel")); });
    const io = createWgpuPageHostIo();
    const request = JSON.stringify({ op: "request-picked-files", accept: fixture.accept });
    expect(JSON.parse(await io(request, null))).toEqual([]);
    const controller = new AbortController(); controller.abort();
    expect(JSON.parse(await io(request, null, controller.signal))).toEqual([]);
    vi.mocked(dom.window.HTMLInputElement.prototype.click).mockImplementation(() => {});
    const pending = new AbortController();
    const answer = io(request, null, pending.signal);
    pending.abort();
    expect(JSON.parse(await answer)).toEqual([]);
  });

  it("keeps the single operation single and rejects excessive plural selections before holding files", async () => {
    const dom = new JSDOM(""); vi.stubGlobal("document", dom.window.document);
    const file = new NodeFile(["a"], "a.obj");
    let count = 1;
    vi.spyOn(dom.window.HTMLInputElement.prototype, "click").mockImplementation(function (this: HTMLInputElement) {
      expect(this.multiple).toBe(count > 1);
      Object.defineProperty(this, "files", { value: Array(count).fill(file) });
      this.dispatchEvent(new dom.window.Event("change"));
    });
    const files = createWgpuPickedFiles(); const io = createWgpuPageHostIo(files);
    expect(JSON.parse(await io(JSON.stringify({ op: "request-picked-file", accept: fixture.accept }), null))).toEqual({ token: 1, name: "a.obj", size: 1, mime: "" });
    count = WGPU_PICKED_FILE_CAPACITY + 1;
    await expect(io(JSON.stringify({ op: "request-picked-files", accept: fixture.accept }), null)).rejects.toThrow("wgpu-picked-files.capacity");
    expect((await files.read(1, 0, 1))[0]).toBe(97);
  });
});
