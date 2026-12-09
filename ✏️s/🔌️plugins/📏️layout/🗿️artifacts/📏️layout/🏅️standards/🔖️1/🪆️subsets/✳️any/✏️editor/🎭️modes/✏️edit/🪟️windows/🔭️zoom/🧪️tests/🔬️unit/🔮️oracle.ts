/** 🔮️ Independent oracle: recomputes the requested framing bounds and revision, and the camera a host derives from a measured viewport. */
import { test, expect } from "bun:test";
import { vec2 } from "gl-matrix";
import fixture from "./🔣️.json";

type Frame = { id: string; x: number; y: number; w: number; h: number };
const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

const bounds = (kind: string, pageId: string, selection: string[]) => {
  const page = fixture.pages.find((candidate) => candidate.id === pageId)!;
  const frames: Frame[] = kind === "page" ? [{ id: "page", x: 0, y: 0, w: page.width, h: page.height }] : page.frames.filter((frame) => selection.includes(frame.id));
  const min = vec2.fromValues(Math.min(...frames.map((frame) => frame.x)), Math.min(...frames.map((frame) => frame.y)));
  const max = vec2.fromValues(Math.max(...frames.map((frame) => frame.x + frame.w)), Math.max(...frames.map((frame) => frame.y + frame.h)));
  return [min[0], min[1], max[0], max[1]];
};

const hostFit = ([x0, y0, x1, y1]: number[], [width, height]: number[], padding: number) => {
  const size = vec2.fromValues(x1 - x0, y1 - y0);
  const centre = vec2.fromValues((x0 + x1) / 2, (y0 + y1) / 2);
  if (size[0] === 0 && size[1] === 0) return { x: centre[0], y: centre[1], zoom: 1 };
  const zoomX = size[0] > 0 ? Math.max(width - 2 * padding, 1) / size[0] : Infinity;
  const zoomY = size[1] > 0 ? Math.max(height - 2 * padding, 1) / size[1] : Infinity;
  return { x: centre[0], y: centre[1], zoom: clamp(Math.min(zoomX, zoomY), fixture.fit.zoomMin, fixture.fit.zoomMax) };
};

test("every framing case requests the world bounds with the next revision", () => {
  for (const row of fixture.framingCases) {
    const expected = row.expected;
    expect(expected.revision).toBe(row.previousRevision + 1);
    expect(expected.padding).toBe(fixture.fit.paddingPx);
    expect(expected.bounds).toEqual(bounds(row.kind, row.page, (row as { selection?: string[] }).selection ?? []));
  }
});

test("a selection without frames on the page cannot be framed", () => {
  for (const row of fixture.refusals) {
    const page = fixture.pages.find((candidate) => candidate.id === row.page)!;
    expect(page.frames.filter((frame) => row.selection.includes(frame.id))).toHaveLength(0);
  }
});

test("the host fits the measured viewport to the requested bounds", () => {
  for (const row of fixture.viewportCases) {
    const camera = hostFit(row.bounds, row.viewport, fixture.fit.paddingPx);
    expect(camera.x).toBeCloseTo(row.expected.x, 9);
    expect(camera.y).toBeCloseTo(row.expected.y, 9);
    expect(camera.zoom).toBeCloseTo(row.expected.zoom, 9);
  }
});

test("the safe fit keeps the page inside the content rect left by the chrome rows", () => {
  const { page: pageId, windows } = fixture.safeFitCases;
  const page = fixture.pages.find((candidate) => candidate.id === pageId)!;
  const padding = fixture.fit.paddingPx;
  for (const { viewport: [width, height], insets } of windows) {
    const zoom = clamp(Math.min((width - insets.left - insets.right - 2 * padding) / page.width, (height - insets.top - insets.bottom - 2 * padding) / page.height), fixture.fit.zoomMin, fixture.fit.zoomMax);
    const centre = vec2.fromValues(page.width / 2, page.height / 2);
    const camera = vec2.fromValues(centre[0] - (insets.left - insets.right) / 2 / zoom, centre[1] - (insets.top - insets.bottom) / 2 / zoom);
    const screen = (point: vec2) => vec2.fromValues((point[0] - camera[0]) * zoom + width / 2, (point[1] - camera[1]) * zoom + height / 2);
    const topLeft = screen(vec2.fromValues(0, 0)), bottomRight = screen(vec2.fromValues(page.width, page.height));
    expect(topLeft[0]).toBeGreaterThanOrEqual(insets.left + padding - 1e-9);
    expect(topLeft[1]).toBeGreaterThanOrEqual(insets.top + padding - 1e-9);
    expect(bottomRight[0]).toBeLessThanOrEqual(width - insets.right - padding + 1e-9);
    expect(bottomRight[1]).toBeLessThanOrEqual(height - insets.bottom - padding + 1e-9);
  }
});

test("routing rows write exactly one window per command and never touch the framing on setCamera", () => {
  type State = { page: string; camera: { x: number; y: number; zoom: number }; framingRevision: number; framingBounds: number[] };
  const initial: State = { page: "page-1", camera: { x: 0, y: 0, zoom: 1 }, framingRevision: 0, framingBounds: [0, 0, 0, 0] };
  const state: Record<string, State> = { blueprint: structuredClone(initial), preview: structuredClone(initial) };
  for (const row of fixture.routing) {
    const next = structuredClone(state);
    const target = next[row.window];
    const args = row.args as { camera?: State["camera"]; page_id?: string };
    if (row.command === "setCamera") target.camera = args.camera!;
    if (row.command === "setActivePage") target.page = args.page_id!;
    if (row.command === "zoomToPage") {
      target.framingRevision += 1;
      target.framingBounds = bounds("page", target.page, []);
    }
    for (const window of Object.keys(state)) if (window !== row.window) expect(next[window]).toEqual(state[window]);
    expect(next).toEqual(row.expected);
    Object.assign(state, next);
  }
});
