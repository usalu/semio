/** 🧍️ `StaffageFigure` renders true paper size, fits its parent without changing the scene, and is accessible.
 * @see ./🥒️.feature — the scenarios */
import { Box2, Vector2 } from "three";
import type { Asset } from "@teaching/staffage";
import tennis from "../../../../🗂️catalog/👤️humans/tennis-player/🔣️.json";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { StaffageFigure, frameOf, figureFrame } from "@teaching/staffage-react";
import { defaultDepictionOptions, depict, evaluate, loadAxonometric, mmPerMetre } from "@teaching/staffage";
import { clipWindow } from "../../🔨️modules/🧮️pipeline/🎥️framing/🟦️.ts";
import { depictionOptions, sceneExtent } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { walker } from "../🧰️support/🧰️.ts";

afterEach(cleanup);

const base = { asset: walker, style: "realistic" as const, scale: { denominator: 100 }, language: "en" as const, viewpoint: "elevation" as const };
const stand = { kind: "pose", pose: "stand" } as const;

describe("🧍️ figure", () => {
  it("is as wide in CSS millimetres as its paper scene at zoom 1 and scales with zoom", () => {
    const options = defaultDepictionOptions("realistic", "dark-line", "en", 100);
    const expected = depict(evaluate(walker, stand, options.representation), options);
    const { container, rerender } = render(<StaffageFigure {...base} view="dark-line" query={stand} />);
    const figure = container.querySelector<HTMLElement>("[data-staffage-figure]")!;
    expect(figure.style.width).toBe(`${expected.widthMm}mm`);
    expect(figure.style.height).toBe(`${expected.heightMm}mm`);
    rerender(<StaffageFigure {...base} view="dark-line" query={stand} zoom={2} />);
    expect(container.querySelector<HTMLElement>("[data-staffage-figure]")!.style.width).toBe(`${expected.widthMm * 2}mm`);
    expect(1.8 * mmPerMetre({ denominator: 100 })).toBeCloseTo(18, 9);
  });

  it("fills the parent in contain mode without taking its size from the scene", () => {
    const { container } = render(<StaffageFigure {...base} view="light-line" fit="contain" query={stand} />);
    const figure = container.querySelector<HTMLElement>("[data-staffage-figure]")!;
    const w = Number(figure.getAttribute("data-width-mm"));
    const h = Number(figure.getAttribute("data-height-mm"));
    expect(figure.style.position).toBe("absolute");
    expect(figure.style.width).toBe("100%");
    expect(figure.style.height).toBe("100%");
    expect(figure.style.aspectRatio).toBe("");
    expect(figure.style.overflow).toBe("hidden");
    const svg = figure.querySelector("svg")!;
    expect(svg.getAttribute("viewBox")).toBe(`0 0 ${w} ${h}`);
    expect(svg.getAttribute("preserveAspectRatio")).toBe("xMidYMid meet");
  });

  it("is a focusable image with a bilingual summary label", () => {
    const { container, rerender } = render(<StaffageFigure {...base} view="thermal" query={stand} />);
    const figure = container.querySelector<HTMLElement>("[data-staffage-figure]")!;
    expect(figure.getAttribute("role")).toBe("img");
    expect(figure.tabIndex).toBe(0);
    expect(figure.getAttribute("aria-label")).toMatch(/pose stand.*thermal view.*scale 1:100/u);
    rerender(<StaffageFigure {...base} language="de" view="thermal" query={stand} />);
    expect(container.querySelector("[data-staffage-figure]")!.getAttribute("aria-label")).toMatch(/Pose stand.*Thermikansicht.*Maßstab 1:100/u);
  });

  it("offers the analytic values as a table alternative to colour and reports evaluation", () => {
    const seen: number[] = [];
    const { container } = render(<StaffageFigure {...base} view="thermal" query={stand} onEvaluated={(frame) => seen.push(Object.keys(frame.thermal.regions).length)} />);
    expect(seen).toHaveLength(1);
    expect(seen[0]).toBeGreaterThan(0);
    const table = container.querySelector("table");
    expect(table).not.toBeNull();
    expect(table!.querySelectorAll("tbody tr").length).toBeGreaterThan(0);
  });

  it.each([[walker.id, walker, "walk"], ["tennis-player", tennis.asset as unknown as Asset, "forehand-swing"]] as const)("keeps %s in one world-aligned window", (_id, asset, clip) => {
    const { fps, durationS } = asset.clips.find(({ id }) => id === clip)!;
    const view = "dark-line";
    const props = { ...base, asset, view, fit: "contain" } as const;
    const queryAt = (timeS: number) => ({ kind: "clip", clip, timeS }) as const;
    const { container, rerender } = render(<StaffageFigure {...props} query={queryAt(0)} />);
    const reference = new Box2();
    const windows = [];
    for (let frame = 0; frame <= Math.ceil(durationS * fps); frame++) {
      const query = queryAt(Math.min(frame / fps, durationS));
      rerender(<StaffageFigure {...props} query={query} />);
      const scene = figureFrame(asset, query, props).scene;
      const origin = scene.metadata.origin;
      reference.expandByPoint(new Vector2(-origin.xMm, -origin.yMm));
      reference.expandByPoint(new Vector2(scene.widthMm - origin.xMm, scene.heightMm - origin.yMm));
      const [x, y, width, height] = container.querySelector("svg")!.getAttribute("viewBox")!.split(" ").map(Number) as [number, number, number, number];
      expect(x).toBeLessThanOrEqual(1e-8);
      expect(y).toBeLessThanOrEqual(1e-8);
      expect(x + width).toBeGreaterThanOrEqual(scene.widthMm - 1e-8);
      expect(y + height).toBeGreaterThanOrEqual(scene.heightMm - 1e-8);
      windows.push([x - scene.metadata.origin.xMm, y - scene.metadata.origin.yMm, width, height].map(value => value.toFixed(7)));
    }
    expect(new Set(windows.map(window => window.join(" "))).size).toBe(1);
    const [left, top, width, height] = windows[0]!.map(Number) as [number, number, number, number];
    expect(left).toBeLessThanOrEqual(reference.min.x + 1e-6);
    expect(top).toBeLessThanOrEqual(reference.min.y + 1e-6);
    expect(left + width).toBeGreaterThanOrEqual(reference.max.x - 1e-6);
    expect(top + height).toBeGreaterThanOrEqual(reference.max.y - 1e-6);
  });

  it("contains the projected tennis swing in the axonometric window", async () => {
    await loadAxonometric();
    const asset = tennis.asset as unknown as Asset;
    const request = { ...base, viewpoint: "axonometric", view: "dark-line" } as const;
    const clip = asset.clips.find(({ id }) => id === asset.presentation.defaultClip)!;
    const query = { kind: "clip", clip: clip.id, timeS: 0 } as const;
    const window = clipWindow(asset, query, depictionOptions(request))!;
    for (const { t } of clip.keys) {
      const extent = sceneExtent(figureFrame(asset, { ...query, timeS: t }, request).scene);
      expect(extent.minX).toBeGreaterThanOrEqual(window.minX - 1e-6);
      expect(extent.minY).toBeGreaterThanOrEqual(window.minY - 1e-6);
      expect(extent.maxX).toBeLessThanOrEqual(window.maxX + 1e-6);
      expect(extent.maxY).toBeLessThanOrEqual(window.maxY + 1e-6);
    }
  });

  it("shares one frame around the origin across views and passes the theme", () => {
    const scenes = (["dark-line", "thermal"] as const).map((view) => figureFrame(walker, stand, { ...base, view }).scene);
    expect(scenes[0]!.widthMm === scenes[1]!.widthMm && scenes[0]!.heightMm === scenes[1]!.heightMm).toBe(false);
    const frame = frameOf(scenes);
    const { container } = render(
      <>
        <StaffageFigure {...base} view="dark-line" query={stand} frame={frame} />
        <StaffageFigure {...base} view="thermal" query={stand} frame={frame} theme="dark" />
      </>,
    );
    const figures = [...container.querySelectorAll<HTMLElement>("[data-staffage-figure]")];
    expect(figures[0]!.style.width).toBe(figures[1]!.style.width);
    expect(figures[0]!.style.height).toBe(figures[1]!.style.height);
    const [a, b] = figures.map((figure, i) => figure.querySelector("svg")!.getAttribute("viewBox")!.split(" ").map(Number).map((v, k) => v - (k < 2 ? [scenes[i]!.metadata.origin.xMm, scenes[i]!.metadata.origin.yMm][k]! : 0)));
    expect(a!.map((v) => +v.toFixed(6))).toEqual(b!.map((v) => +v.toFixed(6)));
  });
});
