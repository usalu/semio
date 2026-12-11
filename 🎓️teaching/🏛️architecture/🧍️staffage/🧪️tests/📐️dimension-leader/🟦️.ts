/** 📐️ Subject of the overall dimension of small objects: when the span between the extension lines is shorter than the value is tall, the value moves above the upper extension line on a leader instead of sitting on the extension lines and ticks.
 *
 * The subject states the layout from the depicted drawing scene; THE REFERENCE is jsdom reading the written SVG (the oracle handler).
 *
 * @see ./🥒️.feature — the scenarios
 */
import { strict as assert } from "node:assert";
import { JSDOM } from "jsdom";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import type { DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { DIMENSION_FIT_MM } from "../../🔨️modules/🎨️depiction/🏷️annotations/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";

const DENOMINATOR = 50;
const TEXT_ABOVE = 0.8;
const TEXT_BELOW = 0.25;
const FIT_MM = 3;

type Layout = { spanMm: number; leader: boolean; textTop: number; textBottom: number; lines: number[]; ticks: number[]; textX: number; tickRight: number; label: string };

const sceneOf = async (id: string): Promise<DrawingScene> => {
  const asset: Asset = (await catalogAssetsById([id])).get(id)!;
  const selector = { kind: "scale", scale: { denominator: DENOMINATOR } } as const;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const o = defaultDepictionOptions("realistic", "dark-line", "en", DENOMINATOR, "elevation");
  return depict(state, { ...o, representation: selector, annotations: { ...o.annotations, legend: false } });
};

function layoutFromScene(scene: DrawingScene): Layout {
  const items = scene.layers.filter((layer) => layer.id === "annotations").flatMap((layer) => layer.items);
  const path = (id: string) => {
    const item = items.find((candidate) => candidate.kind === "path" && candidate.id === id);
    return item?.kind === "path" ? item.commands.filter((command) => command.op !== "Z").map((command) => [command.x!, command.y!] as const) : undefined;
  };
  const top = path("dimension:extension-top")![0]![1];
  const bottom = path("dimension:extension-bottom")![0]![1];
  const text = items.find((candidate) => candidate.kind === "text" && candidate.id === "dimension:text");
  assert.equal(text?.kind, "text");
  if (text?.kind !== "text") throw new Error("no dimension text");
  const tickTop = path("dimension:tick-top")!;
  const tickBottom = path("dimension:tick-bottom")!;
  return {
    spanMm: bottom - top,
    leader: path("dimension:leader") !== undefined,
    textTop: text.y - text.sizeMm * TEXT_ABOVE,
    textBottom: text.y + text.sizeMm * TEXT_BELOW,
    lines: [top, bottom],
    ticks: [Math.min(tickTop[0]![1], tickTop[1]![1]), Math.max(tickTop[0]![1], tickTop[1]![1]), Math.min(tickBottom[0]![1], tickBottom[1]![1]), Math.max(tickBottom[0]![1], tickBottom[1]![1])],
    textX: text.x,
    tickRight: Math.max(tickTop[0]![0], tickTop[1]![0], tickBottom[0]![0], tickBottom[1]![0]),
    label: text.text,
  };
}

function layoutFromSvg(svg: string): Layout {
  const document = new JSDOM(svg, { contentType: "image/svg+xml" }).window.document;
  const numbers = (element: string): number[] => document.getElementById(element)!.getAttribute("d")!.match(/-?\d+(?:\.\d+)?/gu)!.map(Number);
  const top = numbers("dimension-extension-top")[1]!;
  const bottom = numbers("dimension-extension-bottom")[1]!;
  const text = document.getElementById("dimension-text")!;
  const size = Number(text.getAttribute("font-size"));
  const baseline = Number(text.getAttribute("y"));
  const tickTop = numbers("dimension-tick-top");
  const tickBottom = numbers("dimension-tick-bottom");
  return {
    spanMm: bottom - top,
    leader: document.getElementById("dimension-leader") !== null,
    textTop: baseline - size * TEXT_ABOVE,
    textBottom: baseline + size * TEXT_BELOW,
    lines: [top, bottom],
    ticks: [Math.min(tickTop[1]!, tickTop[3]!), Math.max(tickTop[1]!, tickTop[3]!), Math.min(tickBottom[1]!, tickBottom[3]!), Math.max(tickBottom[1]!, tickBottom[3]!)],
    textX: Number(text.getAttribute("x")),
    tickRight: Math.max(tickTop[0]!, tickTop[2]!, tickBottom[0]!, tickBottom[2]!),
    label: text.textContent ?? "",
  };
}

const facts = (layout: Layout, fit: number) => ({
  spanBelowFit: layout.spanMm < fit,
  leader: layout.leader,
  label: layout.label,
  labelAboveLinesAndTicks: layout.textBottom < Math.min(...layout.lines, ...layout.ticks),
  labelRightOfTicks: layout.textX > layout.tickRight,
  labelBetweenLines: layout.textTop > layout.lines[0]! && layout.textBottom < layout.lines[1]!,
});

const scenario = (id: string, label?: string) => ({
  subject: async () => {
    const layout = layoutFromScene(await sceneOf(id));
    if (label !== undefined) assert.equal(layout.label, label);
    return { projection: facts(layout, DIMENSION_FIT_MM) };
  },
  oracle: async () => ({ projection: facts(layoutFromSvg(writeSvg(await sceneOf(id))), FIT_MM) }),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    tealight: scenario("tealight", "0.04 m"),
    "radiator-valve": scenario("thermostatic-radiator-valve"),
    "standing-adult": scenario("standing-adult"),
  },
});
