/** 📬️ What an image export batch hands to the person, read back by fflate and pdf.js. */
import { describe, expect, it } from "vitest";
import { unzipSync } from "fflate";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import fixture from "../🧫️fixtures/📬️delivery/🔣️.json";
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

describe("Icon export delivery", () => {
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
