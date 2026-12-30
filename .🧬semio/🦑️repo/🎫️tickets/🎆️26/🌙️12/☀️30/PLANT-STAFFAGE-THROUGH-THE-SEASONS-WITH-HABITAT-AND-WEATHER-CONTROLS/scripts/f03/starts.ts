/** 🔬️ starts.ts <season.json>: how far the first point of every spray of the Japanese maple lies from the nearest vertex of a true polyhedral limb or from another spray, to judge whether the sprays start in wood. */
import { readFileSync } from "node:fs";
import { readPlant, world, type Vec } from "../kit/🟦️.ts";
import { polyhedra } from "./lib.ts";
const plant = readPlant("japanese-maple");
const season = JSON.parse(readFileSync(process.argv[2]!, "utf8")).season;
const shells = polyhedra(plant, 50, (id) => /^(limb|wood)-/u.test(id));
const points = shells.flatMap((s) => s.points);
const sprays = season.parts.find((p: { id: string }) => p.id === "twigs").scales["50"].body as { id: string; bone: string; sections: { at: Vec }[] }[];
const d = (a: Vec, b: Vec) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const starts = sprays.map((s) => ({ id: s.id, p: world(plant.frames[s.bone]!, s.sections[0]!.at), all: s.sections.map((x) => world(plant.frames[s.bone]!, x.at)) }));
const gaps = starts.map((s) => Math.min(Math.min(...points.map((p) => d(p, s.p))), ...starts.filter((o) => o !== s).flatMap((o) => o.all.map((p) => d(p, s.p)))));
const sorted = [...gaps].sort((a, b) => a - b);
console.log("sprays", gaps.length, "start to nearest limb vertex or spray station: median", sorted[sorted.length >> 1]!.toFixed(3), "p90", sorted[Math.floor(sorted.length * 0.9)]!.toFixed(3), "max", sorted.at(-1)!.toFixed(3), "over 3 cm:", gaps.filter((g) => g > 0.03).length);
