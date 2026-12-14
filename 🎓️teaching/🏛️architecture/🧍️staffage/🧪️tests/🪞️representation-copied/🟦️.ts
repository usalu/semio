/** 🪞️ Copy detection between representations and the plausibility of paper quantities: the owned `compareRepresentations` and `validateAsset` judge hand-made mutations of the fixture figure.
 *
 * THE REFERENCE is shapely (`🐍️.py`): it applies the same mutations with its own code, reads the extent of the drawings with shapely and decides copy, overlap, pen and limiting-size verdicts from the raw documents.
 *
 * @see https://shapely.readthedocs.io/en/stable/manual.html
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/👤️sample-figure/🔣️.json — the figure
 */
import { readFileSync } from "node:fs";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AssetDocument, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { withUnavailableScale } from "../🧰️support/🧰️.ts";
import { compareRepresentations } from "../../🔨️modules/🖨️representation/🟦️.ts";

const original = withUnavailableScale((JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as AssetDocument).asset, 500);
const codes = (asset: Asset): string[] => validateAsset(asset, {}).map((issue) => issue.code);
const edit = (change: (asset: any) => void): Asset => {
  const copy: any = structuredClone(original);
  change(copy);
  return copy;
};
const rep = (asset: Asset, key: string): AuthoredRepresentation => asset.representations[key as "100"] as AuthoredRepresentation;

const scaleShape = (shape: any, f: number): Shape => {
  const s = { ...shape };
  for (const key of ["x0", "y0", "x1", "y1", "r0", "r1", "cx", "cy", "rx", "ry", "x", "y", "w", "h", "r"]) if (typeof s[key] === "number") s[key] *= f;
  if (s.points) s.points = s.points.map(([x, y]: number[]) => [x * f, y * f]);
  if (s.d) s.d = s.d.replace(/([a-df-zA-DF-Z])([^a-df-zA-DF-Z]*)/gu, (_: string, c: string, args: string) => { let i = 0; return c + args.replace(/-?\d*\.?\d+(?:e-?\d+)?/giu, (n: string) => { const at = i++ % 7; return c.toLowerCase() === "a" && at >= 2 && at <= 4 ? n : String(Number(n) * f); }); });
  return s;
};

const views = ["elevation", "front", "plan"];
const arcShape: Shape = { id: "arc", bone: "torso", role: "body", z: 0, filled: false, tone: 0.5, kind: "path", d: "M 0 0 A 0.1 0.2 30 0 1 0.2 0.1 L 0.3 0.1" };
const smallShape: Shape = { id: "small", bone: "torso", role: "body", z: 0, filled: false, tone: 0.5, kind: "path", d: "M 0 0 C -8.333e-05 0.1 0.2 0.1 0.3 0.1" };
const doubled = (a: any): void => {
  a.representations["200"].geometry = Object.fromEntries(views.map((view) => [view, a.representations["100"].geometry[view].map((shape: Shape) => scaleShape(shape, 2))]));
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "separately-authored": {
      subject: () => {
        const found = codes(original);
        for (const code of ["representation-copied", "valid-range-overlap", "pen-units", "limiting-size"]) expect(found).not.toContain(code);
        const kind = compareRepresentations(rep(original, "200"), rep(original, "100")).kind;
        expect(kind).toBe("distinct");
        return { projection: { copied: found.includes("representation-copied"), overlap: found.includes("valid-range-overlap"), penUnits: found.includes("pen-units"), limitingSize: found.includes("limiting-size"), kind } };
      },
    },
    "identical-copy": {
      subject: () => {
        const asset = edit((a) => (a.representations["100"].geometry = structuredClone(a.representations["50"].geometry)));
        const kind = compareRepresentations(rep(asset, "100"), rep(asset, "50")).kind;
        expect(kind).toBe("identical");
        expect(codes(asset)).toContain("representation-copied");
        return { projection: { kind, copied: true } };
      },
    },
    "shapes-deleted": {
      subject: () => {
        const asset = edit((a) => (a.representations["100"].geometry = Object.fromEntries(views.map((view) => [view, structuredClone(a.representations["50"].geometry[view].slice(0, 6))]))));
        const similarity = compareRepresentations(rep(asset, "100"), rep(asset, "50"));
        expect(similarity.kind).toBe("subset");
        expect(similarity.sharedShapes).toBe(18);
        expect(codes(asset)).toContain("representation-copied");
        return { projection: { kind: similarity.kind, shared: similarity.sharedShapes, copied: true } };
      },
    },
    "scaled-copy": {
      subject: () => {
        const asset = edit(doubled);
        const kind = compareRepresentations(rep(asset, "200"), rep(asset, "100")).kind;
        expect(kind).toBe("scaled");
        expect(codes(asset)).toContain("representation-copied");
        return { projection: { kind, copied: true } };
      },
    },
    "scaled-arc-copy": {
      subject: () => {
        const asset = edit((a) => {
          for (const view of views) a.representations["100"].geometry[view].push(arcShape);
          doubled(a);
        });
        const kind = compareRepresentations(rep(asset, "200"), rep(asset, "100")).kind;
        expect(kind).toBe("scaled");
        const d = (rep(asset, "200").geometry.elevation.at(-1) as { d: string }).d;
        expect(d).toBe("M 0 0 A 0.2 0.4 30 0 1 0.4 0.2 L 0.6 0.2");
        return { projection: { kind, d } };
      },
    },
    "scaled-exponent-path": {
      subject: () => {
        const asset = edit((a) => {
          for (const view of views) a.representations["100"].geometry[view].push(smallShape);
          doubled(a);
        });
        expect(() => compareRepresentations(rep(asset, "200"), rep(asset, "100"))).not.toThrow();
        return { projection: { threw: false, kind: compareRepresentations(rep(asset, "200"), rep(asset, "100")).kind } };
      },
    },
    "overlap-and-pens": {
      subject: () => {
        const asset = edit((a) => {
          a.representations["100"].validRange = { minDenominator: 60, maxDenominator: 200 };
          a.representations["100"].pens.body = 0.0003;
        });
        const found = codes(asset);
        expect(found).toEqual(expect.arrayContaining(["valid-range-overlap", "pen-units"]));
        return { projection: { overlap: found.includes("valid-range-overlap"), penUnits: found.includes("pen-units") } };
      },
    },
    "limiting-size": {
      subject: () => {
        const asset = edit((a) => (a.representations["500"].limitingSizeM = 0));
        expect(codes(asset)).toContain("limiting-size");
        return { projection: { limitingSize: codes(asset).includes("limiting-size") } };
      },
    },
  },
});
