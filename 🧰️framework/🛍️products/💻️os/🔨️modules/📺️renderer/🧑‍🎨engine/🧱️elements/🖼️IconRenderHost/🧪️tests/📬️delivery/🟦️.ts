/** 📬️ What an image export batch hands to the person, read back by fflate and pdf.js. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { unzipSync } from "fflate";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import fixture from "../🧫️fixtures/📬️delivery/🔣️.json";
import { copyIconClipboardV1 } from "../../../🏛️ShellHost/⚡️host-effects/📤️export-effects/📋️clipboard/🟦️.ts";
import { OpenWithPromptHostV1 } from "../../../🏛️ShellHost/🧭️open-with/🟦️.tsx";
import { deliverIconExport, type IconExportFile } from "../../📤️export/📬️delivery/🟦️.ts";
import { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId } from "../../📤️export/🟦️.ts";

const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10"/>';
const rendered = async (request: Readonly<Record<string, unknown>>) =>
  request.format === "png" ? { dataUrl: `data:image/png;base64,${btoa("png")}` } : { dataUrl: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`, svgMarkup: svg };

async function deliver(items: { filename: string; request: Record<string, unknown> }[], changes: Partial<Parameters<typeof deliverIconExport>[1]> = {}) {
  const downloads: IconExportFile[] = [], copies: [string, string][] = [], notices: string[] = [];
  const outcome = await deliverIconExport(items, {
    owner: "shooting",
    locale: () => "en",
    render: rendered,
    download: (file) => void downloads.push(file),
    copy: async (png, markup) => void copies.push([new TextDecoder().decode(png), markup]),
    yieldToHost: async () => {},
    announce: (text) => void notices.push(text),
    ...changes,
  });
  return { outcome, downloads, copies, notices };
}

const items = (filenames: readonly string[]) => filenames.map((filename) => ({ filename, request: { format: filename.endsWith(".png") ? "png" : "svg", name: filename } }));

afterEach(() => vi.unstubAllGlobals());

describe("Icon export delivery", () => {
  it.each([{ locale: "en", label: "Copy image" }, { locale: "de", label: "Bild kopieren" }])("retries a denied image write synchronously in $locale", async ({ locale, label }) => {
    let inGesture = false;
    const write = vi.fn().mockRejectedValueOnce(new DOMException("denied", "NotAllowedError")).mockImplementationOnce(async () => { expect(inGesture).toBe(true); });
    vi.stubGlobal("navigator", { clipboard: { write, writeText: async () => { throw new DOMException("denied", "NotAllowedError"); } } });
    vi.stubGlobal("ClipboardItem", class { constructor(_items: unknown) {} });
    const host = new OpenWithPromptHostV1(), controller = new AbortController();
    const copy = copyIconClipboardV1(new Uint8Array([1]), svg, controller.signal, () => true, () => locale, host);
    await vi.waitFor(() => expect(host.snapshot()).not.toBeNull());
    expect(host.snapshot()!.text?.submit).toBe(label);
    inGesture = true;
    host.choose(host.snapshot()!.id, "");
    inGesture = false;
    await copy;
    expect(write).toHaveBeenCalledTimes(2);
  });

  it("drops a denied copy when dismissed, cancelled, or its owner retires", async () => {
    for (const reason of ["dismiss", "cancel", "retire"]) {
      const write = vi.fn(async () => { throw new DOMException("denied", "NotAllowedError"); });
      vi.stubGlobal("navigator", { clipboard: { write, writeText: async () => { throw new DOMException("denied", "NotAllowedError"); } } });
      vi.stubGlobal("ClipboardItem", class { constructor(_items: unknown) {} });
      const host = new OpenWithPromptHostV1(), controller = new AbortController();
      let current = true;
      const copy = copyIconClipboardV1(new Uint8Array([1]), svg, controller.signal, () => current, () => "en", host);
      await vi.waitFor(() => expect(host.snapshot()).not.toBeNull());
      const id = host.snapshot()!.id;
      if (reason === "dismiss") host.cancel(id);
      if (reason === "cancel") controller.abort();
      if (reason === "retire") { current = false; host.choose(id, ""); }
      await expect(copy).rejects.toMatchObject({ name: "AbortError" });
      expect(write).toHaveBeenCalledTimes(1);
    }
  });

  it("does not replace another dialog after a denied copy", async () => {
    vi.stubGlobal("navigator", { clipboard: { write: async () => { throw new DOMException("denied", "NotAllowedError"); }, writeText: async () => { throw new DOMException("denied", "NotAllowedError"); } } });
    vi.stubGlobal("ClipboardItem", class { constructor(_items: unknown) {} });
    const host = new OpenWithPromptHostV1(), controller = new AbortController();
    const original = host.request({ name: "other", options: [], signal: controller.signal });
    const view = host.snapshot();
    await expect(copyIconClipboardV1(new Uint8Array([1]), svg, new AbortController().signal, () => true, () => "en", host)).rejects.toThrow();
    expect(host.snapshot()).toBe(view);
    controller.abort();
    expect(await original).toBeNull();
  });

  it("does not offer a retry for an unsupported image clipboard", async () => {
    vi.stubGlobal("navigator", { clipboard: { writeText: async () => {} } });
    vi.stubGlobal("ClipboardItem", undefined);
    const host = new OpenWithPromptHostV1();
    await expect(copyIconClipboardV1(new Uint8Array([1]), svg, new AbortController().signal, () => true, () => "en", host)).rejects.toThrow();
    expect(host.snapshot()).toBeNull();
  });

  it("runs the ready action inside the submit gesture and drops it on cancellation", async () => {
    const host = new OpenWithPromptHostV1(), controller = new AbortController();
    let inGesture = false, calls = 0;
    const request = host.request({ name: "", options: [], signal: controller.signal, onChoose: () => { expect(inGesture).toBe(true); calls++; } });
    inGesture = true;
    host.choose(host.snapshot()!.id, "");
    inGesture = false;
    expect(await request).toBe("");
    expect(calls).toBe(1);
    const cancelled = host.request({ name: "", options: [], signal: controller.signal, onChoose: () => { calls++; } });
    const id = host.snapshot()!.id;
    controller.abort();
    host.choose(id, "");
    expect(await cancelled).toBeNull();
    expect(calls).toBe(1);
  });

  it.each(fixture.batches)("$name", async (sample) => {
    const { downloads } = await deliver(items(sample.filenames), {
      locale: () => sample.locale,
      render: async (request) => {
        if (request.name === sample.failing) throw new Error("render failure");
        return rendered(request);
      },
    });
    expect(downloads.map((file) => file.filename)).toEqual([sample.download]);
    const file = downloads[0]!;
    if (sample.members.length > 0) expect(Object.keys(unzipSync(file.bytes))).toEqual(sample.members);
    if (sample.pages > 0) {
      const document = await getDocument({ data: file.bytes.slice(), isEvalSupported: false }).promise;
      expect(document.numPages).toBe(sample.pages);
      await document.destroy();
    }
  });

  it("draws a CAD drawing from the vector pipeline, also for a picture shot, and says why one failed", async () => {
    const formats: unknown[] = [];
    const picture = [{ filename: "Front.dxf", request: { format: "png" } }];
    const { downloads } = await deliver(picture, { render: async (request) => (formats.push(request.format), rendered(request)) });
    expect(formats).toEqual(["svg"]);
    expect(downloads[0]!.mimeType).toBe("image/vnd.dxf");
    expect(new TextDecoder().decode(downloads[0]!.bytes)).toContain("$INSUNITS");
    const { outcome, notices } = await deliver(picture, { render: async () => ({ dataUrl: "data:," }) });
    expect(outcome).toBe("failed");
    expect(notices.at(-1)).toBe("Image export failed: Front.dxf: Image export did not produce a drawing");
  });

  it("copies the image and the drawing instead of downloading", async () => {
    const { outcome, downloads, copies, notices } = await deliver([{ filename: "Front.svg", request: { format: "svg", delivery: "clipboard" } }]);
    expect(outcome).toBe("done");
    expect(downloads).toEqual([]);
    expect(copies).toEqual([["png", svg]]);
    expect(notices.at(-1)).toBe("Drawing copied to the clipboard.");
  });

  it("says why a copy failed", async () => {
    const { outcome, notices } = await deliver([{ filename: "Front.svg", request: { delivery: "clipboard" } }], {
      locale: () => "de",
      copy: async () => {
        throw new Error("denied");
      },
    });
    expect(outcome).toBe("failed");
    expect(notices.at(-1)).toBe("Kopieren der Zeichnung fehlgeschlagen: denied");
  });

  it("passes cancellation to clipboard delivery while the copy is waiting", async () => {
    const result = await deliver([{ filename: "Front.svg", request: { delivery: "clipboard" } }], {
      copy: async (_png, _svg, signal) => {
        expect(signal.aborted).toBe(false);
        cancelIconExport(iconExportTaskId(iconExportJobsSnapshot()[0]!.job));
        expect(signal.aborted).toBe(true);
      },
    });
    expect(result.outcome).toBe("cancelled");
  });

  it("retires an export even when clipboard delivery does not settle after cancellation", async () => {
    const copying = Promise.withResolvers<AbortSignal>();
    const result = deliver([{ filename: "Front.svg", request: { delivery: "clipboard" } }], {
      copy: (_png, _svg, signal) => {
        copying.resolve(signal);
        return new Promise(() => {});
      },
    });
    const signal = await copying.promise;
    cancelIconExport(iconExportTaskId(iconExportJobsSnapshot()[0]!.job));
    expect(signal.aborted).toBe(true);
    expect((await result).outcome).toBe("cancelled");
    expect(iconExportJobsSnapshot()).toHaveLength(0);
  });

  it("treats a dismissed copy as cancelled", async () => {
    const { outcome } = await deliver([{ filename: "Front.svg", request: { delivery: "clipboard" } }], {
      copy: async () => { throw new DOMException("dismissed", "AbortError"); },
    });
    expect(outcome).toBe("cancelled");
  });

  it("hands out nothing once cancelled", async () => {
    let renders = 0;
    const { outcome, downloads } = await deliver(items(["Front.svg", "Top.svg", "Side.svg"]), {
      render: async (request) => {
        if (++renders === 2) cancelIconExport(iconExportTaskId(iconExportJobsSnapshot()[0]!.job));
        return rendered(request);
      },
    });
    expect(outcome).toBe("cancelled");
    expect(downloads).toEqual([]);
  });
});
