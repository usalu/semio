/** 📕️ PDF pages of drawings, read back by pdf.js. */
import { describe, expect, it } from "vitest";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import fixture from "../🧫️fixtures/📕️pdf/🔣️.json";
import { iconPdfPage, iconPdfPageCooperatively, writeIconPdf, writeIconPdfCooperatively } from "../../📤️export/📕️pdf/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/📤️svg/🟦️.ts";

const FILLS = new Set<number>([OPS.fill, OPS.eoFill, OPS.fillStroke, OPS.eoFillStroke]);
const STROKES = new Set<number>([OPS.stroke, OPS.closeStroke, OPS.fillStroke, OPS.eoFillStroke]);

async function read(bytes: Uint8Array) {
  const document = await getDocument({ data: bytes.slice(), isEvalSupported: false }).promise;
  const pages = [];
  for (let index = 1; index <= document.numPages; index++) {
    const page = await document.getPage(index);
    const list = await page.getOperatorList();
    const painted = list.fnArray.flatMap((operation, at) => (operation === OPS.constructPath ? [list.argsArray[at][0] as number] : [operation]));
    pages.push({ view: page.view, filled: painted.filter((operation) => FILLS.has(operation)).length, stroked: painted.filter((operation) => STROKES.has(operation)).length, groups: list.fnArray.filter((operation) => operation === OPS.paintFormXObjectBegin).length });
  }
  await document.destroy();
  return pages;
}

describe("Icon PDF export", () => {
  it("writes one page per drawing at its sheet size", async () => {
    const pages = await read(writeIconPdf(fixture.pages.map((sample) => iconPdfPage(sample.svg))));
    expect(pages).toHaveLength(fixture.pages.length);
    for (const [index, sample] of fixture.pages.entries()) {
      const page = pages[index]!;
      expect(page.view[2]).toBeCloseTo((sample.millimetres[0]! * 72) / 25.4, 3);
      expect(page.view[3]).toBeCloseTo((sample.millimetres[1]! * 72) / 25.4, 3);
      expect({ filled: page.filled, stroked: page.stroked, groups: page.groups }).toEqual(sample.expected);
    }
  });

  it("preserves independent inherited fill and stroke alpha in paint order", async () => {
    const document = await getDocument({ data: writeIconPdf([iconPdfPage(fixture.alpha.svg)]), isEvalSupported: false }).promise;
    const page = await document.getPage(1);
    const list = await page.getOperatorList();
    const states = list.fnArray.flatMap((operation, index) => operation === OPS.setGState ? [Object.fromEntries(list.argsArray[index][0])] : []);
    expect(states.map((state) => [state.ca, state.CA])).toEqual(fixture.alpha.expected);
    await document.destroy();
  });

  it("builds the same vector page in cancellable scan and draw steps", async () => {
    const { svg } = fixture.alpha;
    const controller = new AbortController();
    let yields = 0;
    const page = await iconPdfPageCooperatively(svg, { signal: controller.signal, yieldToHost: async () => { yields++; } });
    expect(page).toEqual(iconPdfPage(svg));
    expect(yields).toBeGreaterThan(2);
    const interrupted = new AbortController();
    await expect(iconPdfPageCooperatively(svg, { signal: interrupted.signal, yieldToHost: async () => interrupted.abort() })).rejects.toMatchObject({ name: "AbortError" });
  });

  it("assembles identical PDF bytes cooperatively and stops on cancellation", async () => {
    const page = iconPdfPage(fixture.alpha.svg);
    const pages = [{ ...page, content: "x".repeat(16383) + "😀" + "x".repeat(400000) }];
    const controller = new AbortController();
    let yields = 0;
    const result = await writeIconPdfCooperatively(pages, { signal: controller.signal, yieldToHost: async () => { yields++; } });
    expect(result).toEqual(writeIconPdf(pages));
    expect(yields).toBeGreaterThan(2);
    const interrupted = new AbortController();
    let calls = 0;
    await expect(writeIconPdfCooperatively(pages, { signal: interrupted.signal, yieldToHost: async () => { if (++calls === 3) interrupted.abort(); } })).rejects.toMatchObject({ name: "AbortError" });
    expect(calls).toBe(3);
  });

  it("is deterministic", () => {
    const build = () => Buffer.from(writeIconPdf([iconPdfPage(fixture.pages[0]!.svg)]));
    expect(build().equals(build())).toBe(true);
  });

  it.each(fixture.rejected)("refuses markup it would draw wrongly: %s", (markup) => {
    expect(() => iconPdfPage(markup)).toThrow();
  });

  it("reads every section the drawing writer emits", async () => {
    const paint = { color: "#336699", opacity: 0.5 };
    const loop = [[[-10, -10], [10, -10], [10, 10]] as [number, number][]];
    const chain = [{ points: [[-10, 0], [0, 5], [10, 0]] as [number, number][], closed: false }];
    const svg = await writeSvg(
      {
        width: 200,
        height: 100,
        millimetres: [200, 100],
        targets: [{ name: "Walls", color: "#000000", width: 1 }],
        grouped: true,
        background: paint,
        fills: [{ target: 0, paint, depth: 0, loops: loop }],
        fillOpacity: 0.5,
        caps: [{ target: 0, paint, loops: loop }],
        hatches: [{ target: 0, paint, loops: [[[-5, -5], [5, 5]]] }],
        hatchWidth: 0.25,
        lines: (["hidden-lines", "visible-lines", "outline-lines", "section-lines"] as const).map((section) => ({ section, style: { color: "#000000", width: 1, dashed: section === "hidden-lines" }, chains: [chain] })),
        easing: 2,
      },
      { due: () => false, pause: async () => {} } as Parameters<typeof writeSvg>[1],
    );
    const [page] = await read(writeIconPdf([iconPdfPage(svg)]));
    expect({ filled: page!.filled, stroked: page!.stroked, groups: page!.groups }).toEqual({ filled: 3, stroked: 5, groups: 1 });
  });
});
