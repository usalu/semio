// #region 🧲️Header
/** 🧪️ Breakpoint-policy laws, plus the byte-parity gate that reads the wgpu dock's OWN Rust
 * constants off disk — a policy "shared" only by a comment is a policy that drifts. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import {
  UI_AVAILABLE_HEIGHT,
  UI_MOBILE_MAX_HEIGHT_PX,
  UI_MOBILE_MAX_WIDTH_PX,
  UI_MOBILE_MEDIA_QUERY,
  UI_TABLET_MAX_WIDTH_PX,
  UI_TABLET_MEDIA_QUERY,
  availableViewportHeightPx,
  elementsSurfaceDeviceForLayout,
  elementsSurfaceDeviceForMatches,
  elementsSurfaceDeviceForViewport,
  elementsSurfaceDeviceIsMobile,
  elementsSurfaceDeviceSupportsTabDrag,
} from "../../🟦️.ts";
// #endregion 🔌️Adapters

/** 🗂️ The repo root, walked up from the runner's cwd — `import.meta.url` is a vite `/@fs` URL under this
 * suite's transform, so it cannot be turned into a path here. */
function repoRoot(): string {
  return findWorkspaceRoot(process.cwd());
}

const DOCK_WGPU_SOURCE = resolve(repoRoot(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🎯️targets/🧊️wgpu/🏷️tab-chrome-and-layout-edits/🦀️.rs");
const CSS_PATH = '🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css';
const FIXTURE_PATH = '🧰️framework/🔨️modules/🖱️ui/📱️device/🧫️fixtures/🔣️.json';
const HOST_PATH = '🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚀️boot-html/🟦️.ts';

/** 📐️ The viewport features these queries use, read as the media query level 3 comma list and `and` chain. */
function matchesMediaQuery(query: string, width: number, height: number): boolean {
  return query.split(",").some((list) =>
    [...list.matchAll(/\((min|max)-(width|height): (\d+)px\)/g)].every(([, bound, axis, value]) => {
      const size = axis === "width" ? width : height;
      return bound === "min" ? size >= Number(value) : size <= Number(value);
    }),
  );
}

//#region 📱️Policy
describe("📱️ breakpoint policy", () => {
  it("names a phone, a tablet and a desktop at the exact inclusive boundaries", () => {
    const at = (width: number) => elementsSurfaceDeviceForViewport({ width, height: 900 });
    expect(at(320)).toBe("mobile");
    expect(at(UI_MOBILE_MAX_WIDTH_PX)).toBe("mobile");
    expect(at(UI_MOBILE_MAX_WIDTH_PX + 1)).toBe("tablet");
    expect(at(UI_TABLET_MAX_WIDTH_PX)).toBe("tablet");
    expect(at(UI_TABLET_MAX_WIDTH_PX + 1)).toBe("desktop");
    expect(at(2560)).toBe("desktop");
  });

  const { viewports } = JSON.parse(readFileSync(resolve(repoRoot(), FIXTURE_PATH), "utf8")) as { viewports: { name: string; width: number; height: number; device: "desktop" | "tablet" | "mobile" }[] };

  it.each(viewports)("takes $name ($width x $height) as $device, as the media queries do", ({ width, height, device }) => {
    expect(elementsSurfaceDeviceForViewport({ width, height })).toBe(device);
    expect(elementsSurfaceDeviceForMatches({ mobile: matchesMediaQuery(UI_MOBILE_MEDIA_QUERY, width, height), tablet: matchesMediaQuery(UI_TABLET_MEDIA_QUERY, width, height) })).toBe(device);
  });

  it("falls back to the widest layout when the measurement itself is missing", () => {
    expect(elementsSurfaceDeviceForViewport({ width: Number.NaN, height: Number.NaN })).toBe("desktop");
    expect(elementsSurfaceDeviceForViewport({ width: Number.POSITIVE_INFINITY, height: Number.POSITIVE_INFINITY })).toBe("desktop");
  });

  it("the tablet query is a BAND, so no phone viewport can satisfy both queries", () => {
    expect(UI_MOBILE_MEDIA_QUERY).toBe("(max-width: 767px), (max-height: 499px)");
    expect(UI_TABLET_MEDIA_QUERY).toBe("(min-width: 768px) and (max-width: 1023px) and (min-height: 500px)");
    expect(UI_TABLET_MEDIA_QUERY).toContain(`min-height: ${UI_MOBILE_MAX_HEIGHT_PX + 1}px`);
  });

  it("gives the phone's touch bars to every viewport that is a phone", () => {
    expect(readFileSync(resolve(repoRoot(), CSS_PATH), "utf8")).toContain(`@media ${UI_MOBILE_MEDIA_QUERY} {`);
  });

  it("resolves already-evaluated matches, with mobile winning an overlapping pair", () => {
    expect(elementsSurfaceDeviceForMatches({ mobile: true, tablet: false })).toBe("mobile");
    expect(elementsSurfaceDeviceForMatches({ mobile: false, tablet: true })).toBe("tablet");
    expect(elementsSurfaceDeviceForMatches({ mobile: false, tablet: false })).toBe("desktop");
    expect(elementsSurfaceDeviceForMatches({ mobile: true, tablet: true })).toBe("mobile");
  });

  it("offers desktop and tablet on anything that is not a phone, and a phone ignores the pin", () => {
    expect(elementsSurfaceDeviceForLayout("desktop", undefined)).toBe("desktop");
    expect(elementsSurfaceDeviceForLayout("tablet", undefined)).toBe("tablet");
    expect(elementsSurfaceDeviceForLayout("desktop", "tablet")).toBe("tablet");
    expect(elementsSurfaceDeviceForLayout("tablet", "desktop")).toBe("desktop");
    expect(elementsSurfaceDeviceForLayout("mobile", "desktop")).toBe("mobile");
    expect(elementsSurfaceDeviceForLayout("mobile", "tablet")).toBe("mobile");
    expect(elementsSurfaceDeviceForLayout("mobile", undefined)).toBe("mobile");
  });

  it("only a phone collapses the dock anchors and loses tab drag", () => {
    expect(elementsSurfaceDeviceIsMobile("mobile")).toBe(true);
    expect(elementsSurfaceDeviceIsMobile("tablet")).toBe(false);
    expect(elementsSurfaceDeviceIsMobile("desktop")).toBe(false);
    expect(elementsSurfaceDeviceSupportsTabDrag("mobile")).toBe(false);
    expect(elementsSurfaceDeviceSupportsTabDrag("tablet")).toBe(true);
    expect(elementsSurfaceDeviceSupportsTabDrag("desktop")).toBe(true);
  });
});
//#endregion 📱️Policy

//#region 🧊️WgpuParity
describe("📱️ wgpu dock breakpoint parity", () => {
  /** 🧊️ The wgpu shell compares its own `screen_w` against these literals. If they ever stop matching
   * this module's, the two renderers paint different layouts at the same width — and nothing else in
   * the tree would catch it, because neither side imports the other. */
  it("the wgpu dock declares byte-identical thresholds", () => {
    const source = readFileSync(DOCK_WGPU_SOURCE, "utf8");
    const mobile = /pub const MODE_DOCK_MOBILE_MAX_WIDTH_PX: f32 = ([0-9.]+);/.exec(source);
    const tablet = /pub const MODE_DOCK_TABLET_MAX_WIDTH_PX: f32 = ([0-9.]+);/.exec(source);
    expect(mobile, "🧊️ the wgpu dock no longer declares MODE_DOCK_MOBILE_MAX_WIDTH_PX").toBeTruthy();
    expect(tablet, "🧊️ the wgpu dock no longer declares MODE_DOCK_TABLET_MAX_WIDTH_PX").toBeTruthy();
    expect(Number.parseFloat(mobile![1]!)).toBe(UI_MOBILE_MAX_WIDTH_PX);
    expect(Number.parseFloat(tablet![1]!)).toBe(UI_TABLET_MAX_WIDTH_PX);
  });

  it("the wgpu dock carries a device resolver with the same inclusive-maximum shape", () => {
    const source = readFileSync(DOCK_WGPU_SOURCE, "utf8");
    expect(source).toContain("pub fn mode_dock_device_for_viewport(width_px: f32, height_px: f32) -> &'static str");
    expect(source).toContain("width_px <= MODE_DOCK_MOBILE_MAX_WIDTH_PX");
    expect(source).toContain("width_px <= MODE_DOCK_TABLET_MAX_WIDTH_PX");
    expect(Number.parseFloat(/pub const MODE_DOCK_MOBILE_MAX_HEIGHT_PX: f32 = ([0-9.]+);/.exec(source)![1]!)).toBe(UI_MOBILE_MAX_HEIGHT_PX);
  });
});
//#endregion 🧊️WgpuParity

//#region 📐 Available viewport
describe("📐 available viewport height", () => {
  it("uses the visible viewport when the screen is taller than what the browser toolbar leaves", () => {
    expect(availableViewportHeightPx({ innerHeight: 800, visualHeight: 640 })).toBe(640);
    expect(availableViewportHeightPx({ innerHeight: 800, visualHeight: 640.4 })).toBe(640);
  });

  it("falls back to the screen when the visible viewport is missing", () => {
    expect(availableViewportHeightPx({ innerHeight: 800, visualHeight: null })).toBe(800);
    expect(availableViewportHeightPx({ innerHeight: 800, visualHeight: 0 })).toBe(800);
    expect(availableViewportHeightPx({ innerHeight: 800 })).toBe(800);
    expect(availableViewportHeightPx({ innerHeight: 700, visualHeight: Number.NaN })).toBe(700);
  });

  it("returns zero when neither reading is a usable height", () => {
    expect(availableViewportHeightPx({ innerHeight: 0, visualHeight: 0 })).toBe(0);
    expect(availableViewportHeightPx({ innerHeight: Number.POSITIVE_INFINITY })).toBe(0);
  });

  it("names the CSS length shells use in place of 100vh", () => {
    expect(UI_AVAILABLE_HEIGHT).toBe("var(--ui-available-height, 100dvh)");
  });

  it("the stylesheet and the host boot script both size shells to that available height", () => {
    const root = repoRoot();
    const css = readFileSync(resolve(root, CSS_PATH), "utf8");
    expect(css).toContain("--ui-available-height: 100dvh");
    expect(css).toContain('[data-ui-device="tablet"]');
    expect(css).toContain("min-height: var(--layout-touch-min)");
    expect(css).toContain("min-width: var(--layout-touch-min)");
    expect(css).toContain(".h-screen {\n  height: var(--ui-available-height, 100dvh);");
    const host = readFileSync(resolve(root, HOST_PATH), "utf8");
    const script = /export const PLAYGROUND_PLAY_BOOT_VIEWPORT_SCRIPT = `([\s\S]*?)`;/.exec(host);
    expect(script, "host boot viewport script").toBeTruthy();
    const style = documentFromScript(script![1]!, { innerHeight: 800, visualHeight: 640 });
    expect(style).toBe("640px");
    expect(style).toBe(`${availableViewportHeightPx({ innerHeight: 800, visualHeight: 640 })}px`);
  });
});

/** 📐 Runs the host boot script against a fake window and returns the height it published. */
function documentFromScript(script: string, reading: { readonly innerHeight: number; readonly visualHeight: number }): string {
  const props: Record<string, string> = {};
  const window = {
    innerHeight: reading.innerHeight,
    visualViewport: { height: reading.visualHeight, addEventListener() {} },
    addEventListener() {},
  };
  const document = { documentElement: { style: { getPropertyValue(name: string) { return props[name] ?? ""; }, setProperty(name: string, value: string) { props[name] = value; } } } };
  new Function("window", "document", script)(window, document);
  return props["--ui-available-height"] ?? "";
}
// #endregion 📐 Available viewport
