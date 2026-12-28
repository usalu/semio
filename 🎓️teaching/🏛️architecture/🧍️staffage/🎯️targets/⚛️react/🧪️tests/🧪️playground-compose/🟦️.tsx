/** 🧪️ The playground composition puts every figure at its true paper offset; the event reducer keeps placements clamped and persisted.
 * Independent checks: jsdom's XML parser reads the document and svgelements (the pinned geometry oracle of the library tests) applies its nested viewports, so the bounding boxes show where the drawn rectangles really landed.
 * @see ./🥒️.feature — the scenarios */
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { SVG_NAMESPACE, VIEWS, evaluate, mmPerMetre } from "@teaching/staffage";
import { composeSvg, partOffsetMm, snap, type ComposedPart } from "../../🔨️modules/🧪️playground/🧱️compose/🟦️.ts";
import { compositionRasterSize, exportComposition, exportCompositionPdf, prepareCompositionPdf } from "../../🔨️modules/🧪️playground/📤️export/🟦️.ts";
import { writePdfComposition } from "../../../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { walker } from "../🧰️support/🧰️.ts";
import { ArchiveStore, INITIAL_STATE, memoryStorage, reduce, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { routePlayback } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { svgShapeBoxes } from "../../../../🧪️tests/🧰️support/🐍️.ts";

const block = (x: number, w: number): string => `<svg xmlns="http://www.w3.org/2000/svg" width="20mm" height="40mm" viewBox="0 0 20 40"><rect x="${x}" y="0" width="${w}" height="40" fill="#000000"/></svg>`;
const part = (id: string, xM: number, markup: string, mirrored = false): ComposedPart => ({ id, asset: id, title: id, xM, mirrored, markup, widthMm: 20, heightMm: 40, originXMm: 10, originYMm: 40 });
const options = (scale: number) => ({ scale, view: "light-line", viewpoint: "elevation", lengthM: 10, background: "transparent" as const, language: "en" as const, title: "Playground" });

/** 📏️ The left and right edge of the one black rectangle of a composition in millimetres (svgelements reports CSS pixels of 1/96 inch). */
function blockSpan(svg: string): { readonly first: number; readonly last: number } {
  const directory = mkdtempSync(join(tmpdir(), "staffage-compose-"));
  try {
    const file = join(directory, "composition.svg");
    writeFileSync(file, svg);
    const drawn = svgShapeBoxes(file).filter((box) => box.fill.toLowerCase() === "#000000");
    expect(drawn).toHaveLength(1);
    const pxPerMm = 96 / 25.4;
    return { first: drawn[0]!.minX / pxPerMm, last: drawn[0]!.maxX / pxPerMm };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

describe("🧪️ composition", () => {
  it("sizes a raster from the SVG paper dimensions and caps its longest side", () => {
    const svg = composeSvg([], options(100));
    expect(compositionRasterSize(svg, 2)).toEqual({ widthPx: 232, heightPx: 48 });
    const capped = compositionRasterSize(svg, 1000);
    expect(capped.widthPx).toBe(8192);
    expect(capped.heightPx).toBe(Math.round(24 / 116 * 8192));
    expect(() => compositionRasterSize(svg, 0)).toThrow();
  });
  it("places the nested svg at margin + x·mm-per-metre − origin at 1:100 and 1:50", () => {
    for (const [scale, xM] of [[100, 2], [50, 3]] as const) {
      const doc = new DOMParser().parseFromString(composeSvg([part("a", xM, block(0, 20))], options(scale)), "image/svg+xml");
      expect(doc.querySelector("parsererror")).toBeNull();
      const nested = doc.querySelector("#placement-a > svg")!;
      const expected = partOffsetMm(part("a", xM, ""), scale, 8 + 40);
      expect(Number(nested.getAttribute("x"))).toBeCloseTo(8 + xM * (1000 / scale) - 10, 6);
      expect(Number(nested.getAttribute("x"))).toBeCloseTo(expected.xMm, 6);
      expect(Number(nested.getAttribute("y"))).toBeCloseTo(8, 6);
      expect(mmPerMetre({ denominator: scale })).toBeCloseTo(1000 / scale, 9);
      const root = doc.documentElement;
      expect(root.getAttribute("width")).toMatch(/mm$/u);
      expect(root.getAttribute("viewBox")).toBe(`0 0 ${2 * 8 + 10 * (1000 / scale)} ${root.getAttribute("height")!.replace("mm", "")}`);
    }
  });

  it("records scale, view and assets in title and metadata", () => {
    const doc = new DOMParser().parseFromString(composeSvg([part("a", 1, block(0, 20)), part("b", 4, block(0, 20))], options(100)), "image/svg+xml");
    expect(doc.querySelector("title")!.textContent).toContain("1:100");
    const meta = doc.getElementsByTagName("staffage")[0]!;
    expect(meta.getAttribute("scale")).toBe("1:100");
    expect(meta.getAttribute("assets")).toBe("a b");
    expect(meta.getAttribute("view")).toBe("light-line");
  });

  it("isolates two figures' pattern definitions and references", () => {
    const markup = '<svg><defs><pattern id="dots"/></defs><rect fill="url(#dots)"/></svg>';
    const doc = new DOMParser().parseFromString(composeSvg([part("a", 1, markup), part("b", 4, markup)], options(100)), "image/svg+xml");
    const patterns = [...doc.querySelectorAll("pattern")];
    expect(new Set(patterns.map((pattern) => pattern.id)).size).toBe(2);
    for (const pattern of patterns) {
      expect(pattern.closest("svg")?.querySelector("rect")?.getAttribute("fill")).toBe(`url(#${pattern.id})`);
    }
  });

  it("turns the plan figure around its ground point", () => {
    const piece = { ...part("a", 3, block(0, 20)), liftM: 1, planTurn: { yawDeg: 90, mirrored: true } };
    const doc = new DOMParser().parseFromString(composeSvg([piece], { ...options(100), viewpoint: "plan" }), "image/svg+xml");
    const ground = Number(doc.querySelector("#ground")!.getAttribute("y1"));
    expect(doc.querySelector("#placement-a")?.getAttribute("transform")).toBe(`translate(38 ${ground - 10}) rotate(-90) scale(1 -1) translate(-38 ${10 - ground})`);
  });

  it("places the drawn rectangle (svgelements) at the computed millimetres, mirrored ones reflected about their ground point", () => {
    const lands = (svg: string, first: number, last: number): void => {
      const span = blockSpan(svg);
      expect(span.first).toBeCloseTo(first, 3);
      expect(span.last).toBeCloseTo(last, 3);
    };
    lands(composeSvg([part("a", 2, block(0, 5))], options(100)), 18, 23);
    lands(composeSvg([part("a", 2, block(0, 5), true)], options(100)), 33, 38);
    lands(composeSvg([part("a", 3, block(0, 20))], options(50)), 58, 78);
  });

  it("snaps positions to the grid", () => {
    expect(snap(1.26)).toBeCloseTo(1.25, 9);
    expect(snap(1.234, 0.01)).toBeCloseTo(1.23, 9);
  });
});

describe("🧪️ placement events", () => {
  const placement: Placement = { id: "p1", asset: "walking-commuter", xM: 3, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false, startS: 0, durationS: null, speed: 1, loop: true, holdS: null };

  it("adds, moves, clamps, duplicates and removes", () => {
    let state = reduce(INITIAL_STATE, { type: "placement-added", placement });
    expect(state.playground.placements).toHaveLength(1);
    state = reduce(state, { type: "placement-changed", id: "p1", patch: { xM: 99 } });
    expect(state.playground.placements[0]!.xM).toBe(state.playground.lengthM);
    state = reduce(state, { type: "placement-changed", id: "p1", patch: { xM: -4 } });
    expect(state.playground.placements[0]!.xM).toBe(0);
    state = reduce(state, { type: "placement-duplicated", id: "p1", newId: "p2" });
    expect(state.playground.placements.map((item) => [item.id, item.xM])).toEqual([["p1", 0], ["p2", 0.6]]);
    state = reduce(state, { type: "placement-removed", id: "p1" });
    expect(state.playground.placements.map((item) => item.id)).toEqual(["p2"]);
  });

  it("persists across a reload and survives the address round trip", () => {
    const storage = memoryStorage();
    const first = new ArchiveStore(storage, VIEWS);
    first.dispatch({ type: "placement-added", placement: { ...placement, pick: { kind: "clip", clip: "walk" }, offsetS: 0.5, mirrored: true } });
    first.dispatch({ type: "playground-configured", patch: { scale: 50, view: "thermal" } });
    const second = new ArchiveStore(storage, VIEWS);
    expect(second.getSnapshot().playground).toEqual(first.getSnapshot().playground);
    const shared = playgroundFromParams(playgroundToParams(second.getSnapshot().playground))!;
    expect(shared.scale).toBe(50);
    expect(shared.view).toBe("thermal");
    expect(shared.placements[0]).toMatchObject({ asset: "walking-commuter", xM: 3, pick: { kind: "clip", clip: "walk" }, offsetS: 0.5, mirrored: true });
  });

  it("draws the routed placement at its current position", async () => {
    const composition = {
      ...options(100), viewpoint: "elevation" as const, depthM: 8, view: "dark-line" as const, timelineS: 4,
      placements: [{ ...placement, asset: walker.id, xM: 1, path: [{ xM: 9, zM: 0 }] }],
      assets: new Map([[walker.id, walker]]),
    };
    const figureX = (markup: string, timeS: number) => {
      const doc = new DOMParser().parseFromString(markup, "image/svg+xml");
      expect(doc.querySelector("parsererror")).toBeNull();
      const nested = doc.querySelector("#placement-p1 > svg")!;
      const origin = nested.getElementsByTagNameNS(SVG_NAMESPACE, "scene")[0]!.getAttribute("origin-x-mm");
      const state = evaluate(walker, routePlayback(walker, composition.placements[0]!, timeS, 4).query);
      return Number(nested.getAttribute("x")) + Number(origin) + (state.bones[walker.rig.root]?.origin.x ?? 0) * 10;
    };
    const start = figureX(await exportComposition({ ...composition, timeS: 0 }), 0);
    const halfway = figureX(await exportComposition({ ...composition, timeS: 2 }), 2);
    expect(halfway - start).toBeCloseTo(40, 3);
  });

  it("exports the same routed composition on a vector PDF page at paper size", async () => {
    const composition = { ...options(100), viewpoint: "plan" as const, depthM: 8, view: "dark-line" as const, timelineS: 4, timeS: 2, placements: [{ ...placement, asset: walker.id, xM: 1, yawDeg: 90, mirrored: true, path: [{ xM: 9, zM: 0 }] }], assets: new Map([[walker.id, walker]]) };
    const svg = new DOMParser().parseFromString(await exportComposition(composition), "image/svg+xml");
    const prepared = await prepareCompositionPdf(composition);
    const part = prepared.parts[0]!;
    const pt = 72 / 25.4, origin = part.scene.metadata.origin;
    const [a, b, c, d, e, f] = part.matrix;
    const turn = svg.querySelector("#placement-p1")!.getAttribute("transform")!;
    const angle = Number(/rotate\(([-\d.]+)\)/u.exec(turn)![1]) * Math.PI / 180;
    const mirror = turn.includes("scale(1 -1)") ? -1 : 1;
    expect([a, b, c, d]).toEqual([expect.closeTo(Math.cos(angle), 4), expect.closeTo(-Math.sin(angle), 4), expect.closeTo(Math.sin(angle) * mirror, 4), expect.closeTo(Math.cos(angle) * mirror, 4)]);
    const state = evaluate(walker, routePlayback(walker, composition.placements[0]!, 2, 4).query);
    const x = (origin.xMm + (state.bones[walker.rig.root]?.origin.x ?? 0) * 10) * pt, y = (part.scene.heightMm - origin.yMm) * pt;
    expect(a * x + c * y + e).toBeCloseTo((8 + 5 * 10) * pt, 5);
    expect(b * x + d * y + f).toBeCloseTo((prepared.page.heightMm - Number(svg.querySelector("#ground")!.getAttribute("y1"))) * pt, 2);
    const bytes = writePdfComposition(prepared.page, prepared.parts);
    const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");
    const pdf = await pdfjs.getDocument({ data: bytes.slice() }).promise;
    const page = await pdf.getPage(1);
    expect(page.view[2]).toBeCloseTo(Number(svg.documentElement.getAttribute("width")!.replace("mm", "")) * 72 / 25.4, 2);
    expect(page.view[3]).toBeCloseTo(Number(svg.documentElement.getAttribute("height")!.replace("mm", "")) * 72 / 25.4, 2);
    expect(new TextDecoder().decode(bytes)).toContain(" cm\n");
    expect((await page.getTextContent()).items.length).toBeGreaterThan(0);
    await pdf.destroy();
  });

  it("honours cancellation before starting the PDF worker", async () => {
    const composition = { ...options(100), viewpoint: "plan" as const, depthM: 8, view: "dark-line" as const, timelineS: 4, timeS: 2, placements: [{ ...placement, asset: walker.id }], assets: new Map([[walker.id, walker]]) };
    const controller = new AbortController();
    await expect(exportCompositionPdf(composition, { signal: controller.signal, progress: (_done, _total, label) => { if (label.en === "Writing PDF") controller.abort(); } })).rejects.toMatchObject({ name: "AbortError" });
  });

  it("terminates PDF encoding when cancelled", async () => {
    const composition = { ...options(100), viewpoint: "plan" as const, depthM: 8, view: "dark-line" as const, timelineS: 4, timeS: 2, placements: [{ ...placement, asset: walker.id }], assets: new Map([[walker.id, walker]]) };
    const terminate = vi.fn(), postMessage = vi.fn();
    vi.stubGlobal("Worker", class { terminate = terminate; postMessage = postMessage; onmessage = null; onerror = null; });
    try {
      const controller = new AbortController();
      const pending = exportCompositionPdf(composition, { signal: controller.signal });
      await vi.waitFor(() => expect(postMessage).toHaveBeenCalledOnce());
      controller.abort();
      await expect(pending).rejects.toMatchObject({ name: "AbortError" });
      expect(terminate).toHaveBeenCalledOnce();
    } finally { vi.unstubAllGlobals(); }
  });
});
