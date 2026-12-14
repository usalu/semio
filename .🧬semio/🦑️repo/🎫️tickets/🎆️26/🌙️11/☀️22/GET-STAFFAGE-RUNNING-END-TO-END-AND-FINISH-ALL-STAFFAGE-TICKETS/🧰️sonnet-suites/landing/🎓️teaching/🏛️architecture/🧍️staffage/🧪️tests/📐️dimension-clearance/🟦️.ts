/** 📐️ Subject of the dimension clearance: the overall dimension never touches the drawn geometry, in the side, front and top view at every authored scale.
 *
 * The subject depicts the drawings, measures the clearance with its own segment arithmetic and hands the geometry box and the dimension paths to the shapely oracle (🐍️.py) as its raw output.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the shapely oracle
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { PLANAR_VIEWPOINTS, type Asset, type Viewpoint } from "../../🧬️schema/🟦️.ts";
import type { DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { DIMENSION_GAP_MM } from "../../🔨️modules/🎨️depiction/🏷️annotations/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Point = readonly [number, number];
type Case = { name: string; box: [number, number, number, number]; items: Point[][] };
const GEOMETRY = ["fill", "body", "detail", "texture", "glazing"];
const IDS = ["retractable-bollard", "street-lamp"] as const;
const authored = (asset: Asset): number[] => Object.values(asset.representations).flatMap((rep) => (rep.status === "authored" ? [rep.denominator] : []));

function caseOf(asset: Asset, denominator: number, viewpoint: Viewpoint): Case {
  const selector = { kind: "scale", scale: { denominator } } as const;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const scene: DrawingScene = depict(state, { ...defaultDepictionOptions("realistic", "dark-line", "en", denominator, viewpoint), representation: selector });
  const points = (commands: readonly { op: string; x?: number; y?: number }[]): Point[] => commands.filter((c) => c.op !== "Z").map((c) => [c.x!, c.y!]);
  const geometry = scene.layers.filter((layer) => GEOMETRY.includes(layer.id)).flatMap((layer) => layer.items).flatMap((item) => (item.kind === "path" ? points(item.commands) : []));
  const items = scene.layers.filter((layer) => layer.id === "annotations").flatMap((layer) => layer.items).flatMap((item) => (item.kind === "path" && item.id.startsWith("dimension:") ? [points(item.commands)] : []));
  const xs = geometry.map((p) => p[0]);
  const ys = geometry.map((p) => p[1]);
  return { name: `${asset.id} 1:${denominator} ${viewpoint}`, box: [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)], items };
}

const toSegment = (a: Point, p: Point, q: Point): number => {
  const dx = q[0] - p[0], dy = q[1] - p[1];
  const length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((a[0] - p[0]) * dx + (a[1] - p[1]) * dy) / length));
  return Math.hypot(a[0] - (p[0] + t * dx), a[1] - (p[1] + t * dy));
};
const orient = (a: Point, b: Point, c: Point): number => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const within = (a: Point, b: Point, c: Point): boolean => Math.min(a[0], b[0]) <= c[0] && c[0] <= Math.max(a[0], b[0]) && Math.min(a[1], b[1]) <= c[1] && c[1] <= Math.max(a[1], b[1]);
const crosses = (a: Point, b: Point, c: Point, d: Point): boolean => {
  const [o1, o2, o3, o4] = [orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b)];
  if (o1 * o2 < 0 && o3 * o4 < 0) return true;
  return (o1 === 0 && within(a, b, c)) || (o2 === 0 && within(a, b, d)) || (o3 === 0 && within(c, d, a)) || (o4 === 0 && within(c, d, b));
};

function clearance(entry: Case): { intersects: boolean; distance: number } {
  const [x0, y0, x1, y1] = entry.box;
  const corners: Point[] = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
  const edges = corners.map((corner, index) => [corner, corners[(index + 1) % 4]!] as const);
  let distance = Number.POSITIVE_INFINITY;
  let intersects = false;
  for (const line of entry.items.filter((points) => points.length >= 2))
    for (let i = 0; i + 1 < line.length; i++) {
      const p = line[i]!, q = line[i + 1]!;
      const inside = [p, q].some((point) => point[0] >= x0 && point[0] <= x1 && point[1] >= y0 && point[1] <= y1);
      if (inside || edges.some(([c, d]) => crosses(p, q, c, d))) intersects = true;
      distance = Math.min(distance, ...edges.flatMap(([c, d]) => [toSegment(p, c, d), toSegment(q, c, d), toSegment(c, p, q), toSegment(d, p, q)]));
    }
  return { intersects, distance: intersects ? 0 : distance };
}

const verdict = (cases: readonly Case[]) => ({
  raw: JSON.stringify(cases),
  projection: cases.map((entry) => {
    const measured = clearance(entry);
    return { name: entry.name, hasItems: entry.items.length > 0, intersects: measured.intersects, clear: measured.distance >= DIMENSION_GAP_MM - 1e-6 };
  }),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "bollard-and-lamp": {
      subject: async () => {
        const assets = await catalogAssetsById(IDS);
        return verdict(PLANAR_VIEWPOINTS.flatMap((viewpoint) => [caseOf(assets.get("retractable-bollard")!, 500, viewpoint), caseOf(assets.get("street-lamp")!, 200, viewpoint)]));
      },
    },
    "every-authored-scale": {
      subject: async () => {
        const assets = await catalogAssetsById(IDS);
        return verdict(IDS.flatMap((id) => authored(assets.get(id)!).flatMap((denominator) => PLANAR_VIEWPOINTS.map((viewpoint) => caseOf(assets.get(id)!, denominator, viewpoint)))));
      },
    },
  },
});
