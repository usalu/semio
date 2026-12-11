/** 🧊️ Amendment D1: the glyph solids of a 3D model (force and reaction arrows, moment arcs, the centre-of-mass mark) are the paper size at the scale but at most 0.35 (arrows) and 0.06 (centre-of-mass radius) of the largest extent of the asset, so that at 1:200 and 1:500 the body still fills the frame; drawings keep pure paper sizes. The stream tubes of the air flow follow the same idea: half the paper width of the stream at the scale, but at most 0.012 of the largest extent in radius, the arrow heads shrinking with them.
 *
 * THE REFERENCE is mathjs: the expressions of the amendment are evaluated there; the subject answers with the sizes the owned modules build, the oracle judges the owned scenes against the expressions.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { evaluate as math } from "mathjs";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import type { ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { longestArrowMm } from "../../🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts";
import { FLOW_STYLE } from "../../🔨️modules/🎨️depiction/🌊️flow-view/🟦️.ts";
import { FLOW_MODEL, flowUnitOf } from "../../🔨️modules/🧊️volume/🌊️flow/🟦️.ts";
import { ARROW_SHARE, MASS_SHARE, modelSizing, paperSizing } from "../../🔨️modules/🧊️volume/🪧️glyphs/🟦️.ts";
import { authoredScales, modelOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { type Check, claimed, judge } from "../🧰️support/✅️judge/🟦️.ts";
import { catalogAssetsWithVolume, sampleFigure } from "../🧰️support/🧊️.ts";
import { scaledFigure } from "../🧰️support/🧊️volumes/🟦️.ts";

const extentOf = (asset: Asset): number => Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM);
const node = (document: ModelDocument, suffix: string) => document.nodes.filter((n) => n.id.endsWith(suffix));
const round = (value: number): number | string => (Number.isFinite(value) ? Math.round(value * 1e12) / 1e12 : String(value));

function arrows(document: ModelDocument): number[] {
  return node(document, "-shaft").filter((n) => n.id.includes("arrow-")).map((shaft) => {
    const head = document.nodes.find((n) => n.id === shaft.id.replace(/-shaft$/u, "-head"))!;
    const solid = document.solids.find((s) => s.node === head.id)! as unknown as { profile: [number, number][] };
    const root = document.nodes.find((n) => n.id === shaft.id.replace(/-shaft$/u, ""))!;
    return root.scale[0] * (shaft.scale[1] + head.scale[0] * -solid.profile[0]![0]);
  }).filter((length) => length > 1e-3);
}
const radii = (document: ModelDocument, id: string): number[] => document.solids.filter((s) => s.id.endsWith(id)).map((s) => (s as unknown as { radii: number[] }).radii[0]!);
const withGlyphs = (): readonly Asset[] => [scaledFigure(), ...catalogAssetsWithVolume(["cantilever-balcony", "tied-canopy", "electric-fan-heater"])];

const sizing = (mm: number, extent: number, longest: number) => {
  const scope = { mm, extent, longest, arrowShare: 35 / 100, massShare: 6 / 100 };
  const arrowCap = math("arrowShare * extent", scope) as number;
  return { mm, unit: math("min(mm, arrowCap / longest)", { ...scope, arrowCap }) as number, arrowCapM: arrowCap, arcCapM: math("arrowCap / 2", { arrowCap }) as number, massRadiusM: math("min(13 / 10 * mm, massShare * extent)", scope) as number };
};
const rounded = (value: Record<string, number>): Record<string, number | string> => Object.fromEntries(Object.entries(value).map(([key, item]) => [key, round(item)]));

const modelChecks = (): Check[] => withGlyphs().map((asset): Check => [asset.id, async () => {
  const extent = extentOf(asset);
  let seen = 0;
  for (const scale of authoredScales(asset.volumes)) {
    const document = await modelOf(asset, { style: "realistic", scale, view: "forces" });
    const lengths = arrows(document);
    seen += lengths.length;
    const cap = math("arrowShare * extent", { arrowShare: 35 / 100, extent }) as number;
    for (const length of lengths) expect(length, `1:${scale}`).toBeLessThanOrEqual(cap * (1 + 1e-6));
    if (lengths.length > 0) {
      const paper = longestArrowMm(asset.dimensions.heightM / (scale / 1000)) * (scale / 1000);
      expect(Math.max(...lengths), `longest arrow at 1:${scale}`).toBeCloseTo(math("min(paper, cap)", { paper, cap }) as number, 6);
    }
    for (const radius of radii(document, "centre-of-mass")) expect(radius, `sphere at 1:${scale}`).toBeLessThanOrEqual((math("massShare * extent", { massShare: 6 / 100, extent }) as number) * (1 + 1e-9));
  }
  if (asset.id !== sampleFigure().id) expect(seen, "the asset has force arrows").toBeGreaterThan(0);
}]);

const tubeChecks = (): Check[] => [["stream tubes and arrow heads", async () => {
  expect(FLOW_MODEL.tubeShare).toBe(math("12 / 1000") as number);
  expect(flowUnitOf(50, 1.73)).toBe(math("50 / 1000") as number);
  expect(flowUnitOf(500, 1.73)).toBeCloseTo(math("(12 / 1000 * 1.73) / (3 / 20)") as number, 12);
  const asset = scaledFigure();
  const extent = extentOf(asset);
  for (const scale of authoredScales(asset.volumes)) {
    const document = await modelOf(asset, { style: "realistic", scale, view: "thermal", poses: ["stand"], clips: [] });
    const unit = flowUnitOf(scale, extent);
    const tubes = document.solids.filter((s) => s.kind === "loft" && s.tags?.includes("flow") === true) as unknown as { sections: { rx: number; ry: number }[] }[];
    const heads = document.solids.filter((s) => s.kind === "revolve" && s.tags?.includes("flow") === true) as unknown as { profile: [number, number][] }[];
    expect(tubes.length, `tubes at 1:${scale}`).toBeGreaterThan(0);
    expect(heads.length, `arrow heads at 1:${scale}`).toBeGreaterThan(0);
    const radii = tubes.flatMap((t) => t.sections.map((s) => s.rx));
    for (const t of tubes) for (const s of t.sections) expect(s.ry).toBe(s.rx);
    const widest = math("min(streamMax / 2 * mm, share * extent)", { streamMax: FLOW_STYLE.streamMaxMm, mm: scale / 1000, share: 12 / 1000, extent }) as number;
    expect(Math.max(...radii), `widest tube at 1:${scale}`).toBeLessThanOrEqual(widest * (1 + 1e-12));
    expect(Math.min(...radii), `thinnest tube at 1:${scale}`).toBeGreaterThanOrEqual((math("streamMin / 2 * unit", { streamMin: FLOW_STYLE.streamMinMm, unit }) as number) * (1 - 1e-12));
    for (const h of heads) expect(h.profile).toEqual([[-(math("11 / 10 * unit", { unit }) as number), 0], [-(math("11 / 10 * unit", { unit }) as number), math("75 / 100 / 2 * unit", { unit }) as number], [0, 0]]);
  }
}]];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "cap-shares": {
      subject: () => ({ projection: [ARROW_SHARE, MASS_SHARE] }),
      oracle: () => ({ projection: [math("35 / 100") as number, math("6 / 100") as number] }),
    },
    "sizing-rules": {
      subject: () => ({ projection: { paper: rounded({ ...paperSizing(0.5) } as never), model: rounded({ ...modelSizing(0.5, 2, 10) } as never), fine: rounded({ ...modelSizing(0.001, 2, 10) } as never) } }),
      oracle: () => ({
        projection: {
          paper: rounded({ mm: 0.5, unit: 0.5, arrowCapM: Infinity, arcCapM: Infinity, massRadiusM: math("13 / 10 * 0.5") as number }),
          model: rounded(sizing(0.5, 2, 10)),
          fine: rounded(sizing(0.001, 2, 10)),
        },
      }),
    },
    "model-space-sizes": {
      subject: () => ({ projection: claimed(modelChecks()) }),
      oracle: async () => ({ projection: await judge(modelChecks()) }),
    },
    "stream-tubes": {
      subject: () => ({ projection: claimed(tubeChecks()) }),
      oracle: async () => ({ projection: await judge(tubeChecks()) }),
    },
    "coarse-arrow": {
      subject: () => ({ projection: { coarseNotLonger: true } }),
      oracle: async () => {
        const asset = scaledFigure();
        const longest = async (scale: number) => Math.max(0, ...arrows(await modelOf(asset, { style: "realistic", scale, view: "forces" })));
        return { projection: { coarseNotLonger: (await longest(500)) <= (await longest(50)) + 1e-9 } };
      },
    },
  },
});
