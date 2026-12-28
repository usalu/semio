/** 🧪️ Pages, state steps, keys and pointer zones against the shared cases; the page fits are cross-checked with the canvas framing law. */
import { describe, expect, test } from "bun:test";
import { clamp } from "lodash";
import { fitCanvasFrame } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import { PRESENTATION_PADDING_PX, presentationKey, presentationPages, presentationPointer, presentationStep, type PresentationEvent } from "../../🟦️.ts";

describe("presentation", () => {
  test("pages", () => {
    for (const row of fixture.pages) expect<unknown>(presentationPages(row.artboards as never, row.drawing as never)).toEqual(row.expected);
  });
  test("state steps, keys and pointer zones", () => {
    for (const row of fixture.steps) expect(presentationStep(row.page, row.count, { kind: row.event, page: row.at ?? 0 } as PresentationEvent)).toBe(row.expected);
    for (let at = 0; at < 12; at++) expect(presentationStep(0, 5, { kind: "goTo", page: at })).toBe(clamp(at, 0, 4));
    for (const row of fixture.keys) expect(presentationKey(row.key, row.shift)?.kind ?? null).toBe(row.event as never);
    for (const row of fixture.pointers) expect(presentationPointer(row.x, row.width, row.button)?.kind ?? null).toBe(row.event as never);
  });
  test("each page fits with its margin", () => {
    expect(PRESENTATION_PADDING_PX).toBe(fixture.padding);
    for (const row of fixture.fits) {
      const camera = fitCanvasFrame({ revision: 0, bounds: row.page as never, padding: PRESENTATION_PADDING_PX }, row.size[0]!, row.size[1]!)!;
      expect(camera.x).toBeCloseTo(row.camera.x, 9);
      expect(camera.y).toBeCloseTo(row.camera.y, 9);
      expect(camera.zoom).toBeCloseTo(row.camera.zoom, 9);
    }
  });
});
