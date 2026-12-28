/** 🧊️ Subject of the house model rules: the owned rays and walker judge the box houses of the language-agnostic vectors; trimesh and shapely (🐍️.py) are the oracle that must answer alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏠️house-model/🔣️.json — the vectors
 */
import { readFileSync, readdirSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { MODEL_CODES, judgeModel, modelIssues, type ModelHouse, type Plan } from "../../🔨️modules/🗂️catalog/🏠️house/🧊️model/🟦️.ts";
import type { Body } from "../../🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";

type Box = { id: string; material: string; role: string; min: [number, number, number]; max: [number, number, number] };
type Ring = [number, number][];
type Drawn = { id: string; storey: string; cutM: number; walls: Ring[]; panes: { id: string; ring: Ring; cut: boolean }[] };
type Vector = { name: string; drop: string[]; add: Box[]; dropOpenings: string[]; addWalls: Ring[]; expectCodes: string[] };

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🏠️house-model/🔣️.json", import.meta.url), "utf8")) as { house: any; solids: Box[]; vectors: Vector[] };

const FACES = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];

function body({ id, material, role, min, max }: Box): Body {
  const positions = Float64Array.from([0, 1, 2, 3, 4, 5, 6, 7].flatMap((corner) => [0, 1, 2].map((axis) => ((corner >> axis) & 1 ? max : min)[axis]!)));
  return { id, material, role, positions, indices: Uint32Array.from(FACES.flatMap(([a, b, c, d]) => [a!, b!, c!, a!, c!, d!])) };
}

const ring = (points: Ring) => points.map(([x, y]) => ({ x, y }));

function codes(vector: Vector): string[] {
  const house = structuredClone(fixture.house);
  for (const storey of house.storeys) storey.layout.openings = storey.layout.openings.filter((opening: { id: string }) => !vector.dropOpenings.includes(opening.id));
  const plans: Plan[] = (house.plans as Drawn[]).map((plan) => ({ ...plan, walls: [...plan.walls, ...vector.addWalls].map(ring), panes: plan.panes.map((pane) => ({ ...pane, ring: ring(pane.ring) })) }));
  const solids = [...fixture.solids.filter((solid) => !vector.drop.includes(solid.id)), ...vector.add].map(body);
  const issues = judgeModel(house as ModelHouse, [{ scale: 50, solids, pipes: [], pipeEnds: [], plans }]);
  for (const issue of issues) if (issue.path.length === 0 || issue.message.en.length === 0 || issue.message.de.length === 0) throw new Error(`${issue.code} lacks a path or a bilingual message`);
  return [...new Set(issues.map((issue) => issue.code))].sort();
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-verdicts": { subject: () => ({ projection: fixture.vectors.map((vector) => ({ name: vector.name, codes: codes(vector) })) }) },
    "code-vocabulary": { subject: () => ({ projection: [...MODEL_CODES].sort() }) },
    "catalog-houses": {
      subject: () => {
        const root = new URL("../../🗂️catalog/🏠️houses/", import.meta.url);
        const judged = (id: string): string[] => modelIssues((JSON.parse(readFileSync(new URL(`${id}/🔣️.json`, root), "utf8")) as { asset: Asset }).asset).map((issue) => `${issue.code}: ${issue.message.en}`);
        return { projection: readdirSync(root, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort().map((id) => ({ id, issues: judged(id) })) };
      },
    },
  },
});
