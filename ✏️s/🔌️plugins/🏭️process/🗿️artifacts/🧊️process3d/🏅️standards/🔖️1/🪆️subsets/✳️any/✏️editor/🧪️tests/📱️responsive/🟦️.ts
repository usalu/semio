/** 📱️ Headless responsive laws for Process3D: the shared breakpoint policy classifies the scenario's desktop, portrait, landscape and tablet viewports, its boundaries, pinned layouts and available height, from one language-agnostic fixture the native layout test reads too. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import {
  UI_MOBILE_MAX_HEIGHT_PX,
  UI_MOBILE_MAX_WIDTH_PX,
  UI_TABLET_MAX_WIDTH_PX,
  UI_MOBILE_MEDIA_QUERY,
  UI_TABLET_MEDIA_QUERY,
  availableViewportHeightPx,
  elementsSurfaceDeviceForLayout,
  elementsSurfaceDeviceForMatches,
  elementsSurfaceDeviceForViewport,
  elementsSurfaceDeviceIsMobile,
  elementsSurfaceDeviceSupportsTabDrag,
} from "@semio-tech/ui/device";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/📱️responsive-viewports.json", import.meta.url), "utf8"));

const device = { enum: ["desktop", "tablet", "mobile"] };
const schema = {
  type: "object",
  additionalProperties: false,
  required: ["viewports", "boundaries", "nonFiniteWidthDevice", "pinned", "availableHeight", "layout"],
  properties: {
    viewports: { type: "array", minItems: 3, items: { type: "object", additionalProperties: false, required: ["name", "width", "height", "device", "dockAnchors", "tabDrag"], properties: { name: { type: "string" }, width: { type: "integer", minimum: 1 }, height: { type: "integer", minimum: 1 }, device, dockAnchors: { type: "boolean" }, tabDrag: { type: "boolean" } } } },
    boundaries: { type: "array", minItems: 5, items: { type: "object", additionalProperties: false, required: ["width", "height", "device"], properties: { width: { type: "integer", minimum: 0 }, height: { type: "integer", minimum: 0 }, device } } },
    nonFiniteWidthDevice: device,
    pinned: { type: "array", minItems: 4, items: { type: "object", additionalProperties: false, required: ["measured", "layout", "device"], properties: { measured: device, layout: { enum: ["desktop", "tablet", null] }, device } } },
    availableHeight: { type: "array", minItems: 4, items: { type: "object", additionalProperties: false, required: ["innerHeight", "visualHeight", "height"], properties: { innerHeight: { type: "number" }, visualHeight: { type: ["number", "null"] }, height: { type: "integer", minimum: 0 } } } },
    layout: { type: "object", additionalProperties: false, required: ["stacks", "splits", "windows", "title"], properties: { stacks: { const: 1 }, splits: { const: 0 }, windows: { const: 1 }, title: { type: "string", minLength: 1 } } },
  },
};

const independent = ({ width, height }: { width: number; height: number }) => (width <= 767 || height <= 499 ? "mobile" : width <= 1023 ? "tablet" : "desktop");

test("the responsive fixture conforms to its schema", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

test("the scenario viewports classify as declared and carry the declared dock capabilities", () => {
  for (const viewport of fixture.viewports) {
    const actual = elementsSurfaceDeviceForViewport(viewport);
    expect(actual, viewport.name).toBe(viewport.device);
    expect(independent(viewport), viewport.name).toBe(viewport.device);
    expect(!elementsSurfaceDeviceIsMobile(actual), viewport.name).toBe(viewport.dockAnchors);
    expect(elementsSurfaceDeviceSupportsTabDrag(actual), viewport.name).toBe(viewport.tabDrag);
  }
});

test("breakpoint boundaries are inclusive maxima and a non-finite width reads as the widest layout", () => {
  expect(UI_MOBILE_MAX_WIDTH_PX).toBe(767);
  expect(UI_TABLET_MAX_WIDTH_PX).toBe(1023);
  expect(UI_MOBILE_MAX_HEIGHT_PX).toBe(499);
  for (const row of fixture.boundaries) expect(elementsSurfaceDeviceForViewport(row), `${row.width}x${row.height}`).toBe(row.device);
  for (const width of [Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY]) expect(elementsSurfaceDeviceForViewport({ width, height: width })).toBe(fixture.nonFiniteWidthDevice);
  expect(UI_MOBILE_MEDIA_QUERY).toBe("(max-width: 767px), (max-height: 499px)");
  expect(UI_TABLET_MEDIA_QUERY).toBe("(min-width: 768px) and (max-width: 1023px) and (min-height: 500px)");
});

test("media query matches resolve mobile over tablet over desktop", () => {
  expect(elementsSurfaceDeviceForMatches({ mobile: true, tablet: true })).toBe("mobile");
  expect(elementsSurfaceDeviceForMatches({ mobile: false, tablet: true })).toBe("tablet");
  expect(elementsSurfaceDeviceForMatches({ mobile: false, tablet: false })).toBe("desktop");
});

test("a pinned layout wins on a wide window and never turns a phone into a larger device", () => {
  for (const row of fixture.pinned) expect(elementsSurfaceDeviceForLayout(row.measured, row.layout ?? undefined), JSON.stringify(row)).toBe(row.device);
});

test("the available height prefers a positive visual reading and never goes negative", () => {
  for (const row of fixture.availableHeight) expect(availableViewportHeightPx({ innerHeight: row.innerHeight, visualHeight: row.visualHeight }), JSON.stringify(row)).toBe(row.height);
});
