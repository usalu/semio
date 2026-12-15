/** 🧬️ The parsed SVG templates are bounded by what they weigh, not by how many they are: a live figure of a heavy asset shows a different markup of thousands of nodes on every frame, and a thousand kept fragments of those are gigabytes of detached nodes.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🧮️pipeline/🧬️svg/🟦️.ts — the template cache */
import { afterEach, describe, expect, it, vi } from "vitest";
import { drawingScene } from "../../../../🧪️tests/🧰️support/🧰️.ts";
import { writeSvg } from "../../../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { SVG_TEMPLATE_BUDGET_CHARACTERS, svgTemplateLoad, writeSvgMarkup } from "../../🔨️modules/🧮️pipeline/🧬️svg/🟦️.ts";

const frame = (index: number, segments: number): string => `<svg viewBox="0 0 1 1"><path data-frame="${index}" d="${"M0 0L1 1".repeat(segments)}"/></svg>`;

afterEach(() => void vi.restoreAllMocks());

describe("🧬️ svg templates", () => {
  it("never keeps more template weight than the budget and shows the latest frame", () => {
    const host = document.createElement("div");
    const heavy = frame(0, 20_000).length;
    const frames = Math.ceil((SVG_TEMPLATE_BUDGET_CHARACTERS / heavy) * 3);
    let peak = 0;
    for (let index = 0; index < frames; index += 1) {
      writeSvgMarkup(host, frame(index, 20_000));
      peak = Math.max(peak, svgTemplateLoad().characters);
    }
    expect(peak).toBeLessThanOrEqual(SVG_TEMPLATE_BUDGET_CHARACTERS);
    expect(peak).toBeGreaterThan(SVG_TEMPLATE_BUDGET_CHARACTERS / 2);
    expect(svgTemplateLoad().templates).toBeLessThan(frames);
    expect(host.querySelector("path")?.getAttribute("data-frame")).toBe(String(frames - 1));
  });

  it("parses each frame of a short loop once", () => {
    const host = document.createElement("div");
    const created = vi.spyOn(document, "createElement");
    for (let cycle = 0; cycle < 2; cycle += 1) for (let index = 0; index < 12; index += 1) writeSvgMarkup(host, frame(1000 + index, 10));
    expect(created.mock.calls.filter(([tag]) => tag === "template")).toHaveLength(12);
    expect(host.querySelector("path")?.getAttribute("data-frame")).toBe("1011");
  });

  it("shows a frame heavier than the whole budget without keeping it", () => {
    const host = document.createElement("div");
    const before = svgTemplateLoad();
    const giant = frame(5000, Math.ceil(SVG_TEMPLATE_BUDGET_CHARACTERS / 8) + 1);
    expect(giant.length).toBeGreaterThan(SVG_TEMPLATE_BUDGET_CHARACTERS);
    writeSvgMarkup(host, giant);
    expect(host.querySelector("path")?.getAttribute("data-frame")).toBe("5000");
    expect(svgTemplateLoad()).toEqual(before);
  });

  it("gives the patterns of every figure instance ids of its own, so a hidden figure cannot take the pattern of a visible one", () => {
    const markup = writeSvg(
      {
        ...drawingScene(),
        metadata: { ...drawingScene().metadata, representation: { kind: "scale", denominator: 50, requested: 50, exact: true }, resolution: "authored", profile: "style-paint", omittedValues: 0, style: "goofy" },
        widthMm: 10,
        heightMm: 10,
        background: null,
        legends: [],
        layers: [{ id: "fill", title: { en: "Fill", de: "Füllung" }, items: [{ kind: "path", id: "tone:a", commands: [{ op: "M", x: 0, y: 0 }, { op: "L", x: 10, y: 0 }, { op: "L", x: 10, y: 10 }, { op: "Z" }], fill: { color: "#001117", screen: { spacingMm: 1, angleDeg: 45, radiusMm: 0.2, origin: { x: 0, y: 0 } } } }] }],
      },
      { compact: true },
    );
    const hidden = document.createElement("div");
    hidden.style.display = "none";
    const visible = document.createElement("div");
    document.body.append(hidden, visible);
    writeSvgMarkup(hidden, markup);
    writeSvgMarkup(visible, markup);
    const ids = [...document.querySelectorAll("pattern")].map((pattern) => pattern.id);
    expect(ids).toHaveLength(2);
    expect(new Set(ids).size).toBe(2);
    for (const host of [hidden, visible]) {
      const own = host.querySelector("pattern")!.id;
      expect(host.querySelector(`path[fill^="url("]`)!.getAttribute("fill")).toBe(`url(#${own})`);
      expect(document.getElementById(own)).toBe(host.querySelector("pattern"));
    }
    writeSvgMarkup(visible, markup);
    expect(visible.querySelector("pattern")!.id).toBe(ids[1]);
    expect(markup).toContain('<pattern id="staffage-screen-');
    hidden.remove();
    visible.remove();
  });
});
