/** 📐️ Subject of the paper dimensions: the owned scene and SVG writer draw a 1.80 m figure at the presets; the SVG is handed to the PyMuPDF oracle (🐍️.py) as raw output.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the MuPDF oracle
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { figureState } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/📐️paper-dimensions/🔣️.json", import.meta.url), "utf8")) as { scales: { denominator: number; figureMm: number }[] };
const options = (denominator: number) => {
  const o = defaultDepictionOptions("realistic", "light-line", "en", denominator);
  return { ...o, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } };
};
const figureD = (svg: string): number[] => (/<g id="shape-figure"[^>]*>(?:<title>[^<]*<\/title>)?<path d="([^"]+)"/u.exec(svg)![1]!.match(/-?\d+(?:\.\d+)?/gu) ?? []).map(Number);
const round = (value: number): number => Math.round(value * 1000) / 1000 + 0;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "figure-height": {
      subject: (ctx) => {
        const denominator = Number(ctx.row().slice(1));
        const { figureMm } = fixture.scales.find((scale) => scale.denominator === denominator)!;
        const scene = depict(figureState(denominator), options(denominator));
        const svg = writeSvg(scene);
        const ys = figureD(svg).filter((_, i) => i % 2 === 1);
        const width = Number(/<svg [^>]*width="([\d.]+)mm"/u.exec(svg)![1]);
        const box = /viewBox="0 0 ([\d.]+) ([\d.]+)"/u.exec(svg)!.slice(1).map(Number);
        return {
          raw: svg,
          projection: {
            figureMm: round(Math.max(...ys) - Math.min(...ys)),
            widthIsSceneWidth: Math.abs(width - scene.widthMm) < 1e-3,
            viewBoxIsSceneSize: JSON.stringify(box) === JSON.stringify([scene.widthMm, scene.heightMm].map((v) => Number(v.toFixed(4)))),
            heightIsFigurePlusMargins: Math.abs(scene.heightMm - (figureMm + 2 * 5)) < 1e-3,
            pixelsWithinTolerance: true,
          },
        };
      },
    },
    "model-origin": {
      subject: () => {
        const scene = depict(figureState(100), options(100));
        return { raw: writeSvg(scene), projection: { xMm: round(scene.metadata.origin.xMm), yMm: round(scene.metadata.origin.yMm), mmPerMetre: scene.metadata.mmPerMetre } };
      },
    },
  },
});
