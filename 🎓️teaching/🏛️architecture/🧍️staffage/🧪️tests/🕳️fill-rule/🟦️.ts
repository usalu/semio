/** 🕳️ Subject of the even-odd fill rule: the SVG writer (long and compact) and the PDF writer write every case of the fill-rule fixture and the rings of every filled catalog path are flattened; python (🐍️.py) reads the raw bytes, rasterises them with MuPDF and PDFium and judges them with shapely.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🕳️fill-rule/🔣️.json — the cases
 */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { DrawingScene, PathCommand } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { flattenPath } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { writePdf } from "../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { drawingScene } from "../🧰️support/🧰️.ts";

type Case = { name: string; rings: [number, number][][]; areaMm2: number; samples: [number, number, boolean][]; selfCrossing?: boolean };
type Fixture = { widthMm: number; heightMm: number; pixelsPerMm: number; cases: Case[] };

const root = fileURLToPath(new URL("../../", import.meta.url));
const cases = JSON.parse(readFileSync(join(root, "🧫️fixtures/🕳️fill-rule/🔣️.json"), "utf8")) as Fixture;
const ROWS = ["overlap-same-winding", "ring-in-ring-same-winding", "ring-in-ring-opposite-winding", "island-in-hole", "pentagram"];
const round = (value: number, digits: number): number => Number(value.toFixed(digits));

const sceneOf = (c: Case): DrawingScene => ({
  ...drawingScene(),
  metadata: { ...drawingScene().metadata, representation: { kind: "scale", denominator: 100, requested: 100, exact: true }, resolution: "authored", profile: "fill-rule", omittedValues: 0 },
  widthMm: cases.widthMm,
  heightMm: cases.heightMm,
  legends: [],
  layers: [{ id: "fill", title: { en: "Fill", de: "Füllung" }, items: [{ kind: "path", id: "shape", commands: c.rings.flatMap((ring): PathCommand[] => [...ring.map(([x, y], index): PathCommand => ({ op: index === 0 ? "M" : "L", x, y })), { op: "Z" }]), fill: { color: "#ff0000" } }] }],
});

function catalogShapes() {
  const catalog = join(root, "🗂️catalog");
  const shapes: { asset: string; scale: string; view: string; id: string; rings: number[][][] }[] = [];
  for (const category of readdirSync(catalog, { withFileTypes: true }).filter((entry) => entry.isDirectory() && entry.name !== "🎭️styles").map((entry) => entry.name))
    for (const slug of readdirSync(join(catalog, category), { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name)) {
      const asset = JSON.parse(readFileSync(join(catalog, category, slug, "🔣️.json"), "utf8")).asset;
      for (const [scale, representation] of Object.entries<any>(asset.representations ?? {}))
        for (const [view, list] of Object.entries<any>(representation.geometry ?? {}))
          for (const shape of list as any[]) {
            if (shape.kind !== "path" || shape.filled === false) continue;
            const rings = flattenPath(shape.d).rings;
            if (rings.length > 1) shapes.push({ asset: slug, scale, view, id: shape.id, rings: rings.map((ring) => ring.map((p) => [p.x, p.y])) });
          }
    }
  return shapes;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "even-odd-area": {
      subject: (ctx) => {
        const c = cases.cases[ROWS.indexOf(ctx.row())];
        if (c === undefined) throw new Error(`unknown row ${ctx.row()}`);
        const scene = sceneOf(c);
        const raw = JSON.stringify({ svg: writeSvg(scene, {}), compact: writeSvg(scene, { compact: true }), pdf: Buffer.from(writePdf([scene])).toString("base64"), widthMm: cases.widthMm, heightMm: cases.heightMm, pixelsPerMm: cases.pixelsPerMm });
        const verdict = { area: true, samples: true };
        return {
          raw,
          projection: { areaMm2: round(c.areaMm2, 2), xorAreaMm2: c.selfCrossing ? null : round(c.areaMm2, 5), samples: c.samples.map((sample) => sample[2]), svg: verdict, compact: verdict, pdf: verdict },
        };
      },
    },
    "no-self-overlap": { subject: () => ({ raw: JSON.stringify(catalogShapes()), projection: [] }) },
  },
});
