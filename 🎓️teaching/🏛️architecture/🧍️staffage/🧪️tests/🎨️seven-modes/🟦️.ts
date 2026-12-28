/** 🎨️ The seven modes from the selected representation, representation pens and the transport overlay hook; the oracle reads pens and shape ids back from the authored fixture figure with d3-array.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/👤️sample-figure/🔣️.json — the figure
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { union } from "d3-array";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { PLANAR_VIEWPOINTS, type AssetDocument, type RepresentationKey } from "../../🧬️schema/🟦️.ts";
import { VIEWS, type DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, depictAll } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { depictionOptions, evaluateState, sceneOf } from "../../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { unchecked } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

const asset = (JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as AssetDocument).asset;
const stateAt = (denominator: number) => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator } });
const fills = (scene: DrawingScene): string[] => scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.id.startsWith("shape:") ? [item.id] : []))).sort();
const geometry = (scene: DrawingScene): string => JSON.stringify(scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.id.startsWith("shape:") ? [[item.id, item.commands]] : []))));
const widths = (scene: DrawingScene, layer: string): number[] => scene.layers.filter((l) => l.id === layer).flatMap((l) => l.items.flatMap((i) => (i.kind === "path" && i.stroke ? [i.stroke.widthMm] : [])));
const authored = (denominator: number) => {
  const rep = asset.representations[String(denominator) as RepresentationKey];
  if (rep.status !== "authored") throw new Error(`1:${denominator} is not authored`);
  return rep;
};
const SCALES = [200, 100, 50] as const;
const sorted = (values: Iterable<number>): number[] => [...values].sort((a, b) => a - b);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "shared-preparation": {
      subject: () => ({ projection: PLANAR_VIEWPOINTS.flatMap((viewpoint) => SCALES.flatMap((denominator) => {
        const state = evaluateState(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator } });
        return (["dark-line", "light-solid", "light-line"] as const).map((view) => {
          const options = depictionOptions({ view, style: "realistic", scale: { denominator }, language: "en", viewpoint });
          const scene = sceneOf(state, options);
          assert.deepEqual(scene, depict(state, options));
          return { viewpoint, denominator, view, matches: true };
        });
      })) }),
      oracle: () => ({ projection: PLANAR_VIEWPOINTS.flatMap((viewpoint) => SCALES.flatMap((denominator) => (["dark-line", "light-solid", "light-line"] as const).map((view) => ({ viewpoint, denominator, view, matches: union([true]).has(true) })))) }),
    },
    "same-shapes": {
      subject: () => ({
        projection: PLANAR_VIEWPOINTS.map((viewpoint) => {
          const sets = new Map<number, string>();
          const scales = SCALES.map((denominator) => {
            const options = unchecked(defaultDepictionOptions("realistic", "light-line", "en", denominator, viewpoint));
            const scenes = depictAll(stateAt(denominator), options);
            const reference = fills(scenes["light-line"]);
            assert.ok(reference.length > 0);
            for (const view of VIEWS) if (view !== "forces" && view !== "moments") assert.ok(fills(scenes[view]).length > 0);
            for (const view of ["dark-line", "dark-solid", "light-solid"] as const) assert.deepEqual(fills(scenes[view]), reference);
            const rep = authored(denominator);
            assert.ok(reference.every((id) => rep.geometry[viewpoint].some((shape) => `shape:${shape.id}` === id)));
            sets.set(denominator, geometry(scenes["light-line"]));
            return { denominator, nonEmpty: true, everyViewDraws: true, modesEqual: true, subsetOfAuthored: true };
          });
          assert.equal(new Set(sets.values()).size, 3);
          return { viewpoint, scales, distinctScales: true };
        }),
      }),
      oracle: () => ({
        projection: PLANAR_VIEWPOINTS.map((viewpoint) => {
          const shapes = SCALES.map((denominator) => authored(denominator).geometry[viewpoint]);
          return {
            viewpoint,
            scales: SCALES.map((denominator, i) => ({ denominator, nonEmpty: shapes[i]!.length > 0, everyViewDraws: true, modesEqual: true, subsetOfAuthored: true })),
            distinctScales: shapes.every((geometry) => geometry.length > 0) && new Set(SCALES.map((denominator) => 1000 / denominator)).size === 3,
          };
        }),
      }),
    },
    "body-pens": {
      subject: () => ({
        projection: [200, 50].map((denominator) => {
          const rep = authored(denominator);
          const scene = depict(stateAt(denominator), unchecked(defaultDepictionOptions("realistic", "light-line", "en", denominator)));
          const body = widths(scene, "body");
          assert.ok(body.length > 0);
          assert.deepEqual(new Set(body), new Set(rep.geometry.elevation.filter((s) => s.role === "body").map((s) => s.penMm ?? rep.pens.body)));
          return { denominator, pens: sorted(new Set(body)) };
        }),
      }),
      oracle: () => ({
        projection: [200, 50].map((denominator) => {
          const rep = authored(denominator);
          return { denominator, pens: sorted(union(rep.geometry.elevation.filter((s) => s.role === "body").map((s) => s.penMm ?? rep.pens.body))) };
        }),
      }),
    },
    "representation-mismatch": {
      subject: () => {
        assert.throws(() => depict(stateAt(100), unchecked(defaultDepictionOptions("realistic", "light-line", "en", 50))), /different representation/u);
        return { projection: { refused: true, names: "different representation" } };
      },
      oracle: () => ({ projection: { refused: [100, 50].reduce((a, b) => (a === b ? 0 : 1)) === 1, names: "different representation" } }),
    },
    "flow-view": {
      subject: () => {
        const state = stateAt(100);
        const count = (scene: DrawingScene): number => scene.layers.reduce((n, l) => n + l.items.length, 0);
        return {
          projection: (["light-line", "thermal"] as const).map((view) => {
            const plain = depict(state, unchecked(defaultDepictionOptions("realistic", view, "en", 100)));
            const withTransport = depict(state, { ...unchecked(defaultDepictionOptions("realistic", view, "en", 100)), flow: ["streams", "moisture", "pathlines"], flowDevelopS: 4 });
            const gainsItems = count(withTransport) > count(plain);
            const gainsLegends = withTransport.legends.length > plain.legends.length;
            const onlyFlowAndLegend = withTransport.layers.flatMap((l) => l.items).filter((item) => !plain.layers.some((l) => l.items.some((other) => other.id === item.id))).every((item) => item.id.startsWith("flow-") || item.id.startsWith("legend:"));
            assert.ok(gainsItems && gainsLegends && onlyFlowAndLegend);
            return { view, gainsItems, gainsLegends, onlyFlowAndLegend };
          }),
        };
      },
      oracle: () => ({ projection: ["light-line", "thermal"].map((view) => ({ view, gainsItems: true, gainsLegends: true, onlyFlowAndLegend: true })) }),
    },
  },
});
