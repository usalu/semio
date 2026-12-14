/** 🧿️ The exposed area of a solid judged with outward normals: an inside-out closed solid, a loft with its caps off and a solid that touches another exactly give the area of the body that is really exposed, whatever the winding of their triangles, and `isClosed` is the kernel's closedness. The subject measures the tessellated solids with the owned kernel; trimesh (`🐍️.py`) builds the same bodies itself and is the oracle.
 *
 * @see ./🐍️.py — the trimesh oracle
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts — `exposedArea`, `orientationOf`, `isClosed`
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { tessellateSolid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { exposedArea, isClosed } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts";
import type { World } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const QUALITY = { chordM: 0.0005, minSegments: 64, maxSegments: 64 };
const solid = (extra: Record<string, unknown>) => ({ id: "s", node: "n", material: "m", ...extra }) as never;
const IDENTITY = { u: { x: 1, y: 0, z: 0 }, v: { x: 0, y: 1, z: 0 }, w: { x: 0, y: 0, z: 1 } };
const world = (id: string, g: { positions: number[]; indices: number[] }, options: { inside?: boolean; mirror?: boolean } = {}): World => {
  const positions = Float64Array.from(g.positions);
  const indices = Uint32Array.from(g.indices);
  if (options.inside) for (let i = 0; i < indices.length; i += 3) [indices[i + 1], indices[i + 2]] = [indices[i + 2]!, indices[i + 1]!];
  return { id, positions, indices, ...(options.mirror ? { frame: { u: { x: -1, y: 0, z: 0 }, v: IDENTITY.v, w: IDENTITY.w } } : {}) };
};
const box = (centre: number[], size: number[]) => tessellateSolid(solid({ kind: "box", size, transform: { translation: centre } }), QUALITY);
const tube = (z0: number, z1: number, caps: boolean) => tessellateSolid(solid({ kind: "loft", sections: [{ at: [0, 0, z0], rx: 0.1, ry: 0.1 }, { at: [0, 0, z1], rx: 0.1, ry: 0.1 }], capStart: caps, capEnd: caps }), QUALITY);
const cylinder = () => tessellateSolid(solid({ kind: "revolve", profile: [[0, 0], [0, 0.1], [1, 0.1], [1, 0]], axis: [0, 0, 1], origin: [0, 0, 0] }), QUALITY);
const mirrored = (g: { positions: number[]; indices: number[] }) => ({ positions: g.positions.map((v, i) => (i % 3 === 0 ? -v : v)), indices: g.indices });

type Case = { id: string; targets: World[]; againstWorlds: World[]; expected: number };
const lateral = 2 * Math.PI * 0.1 * 1;
const cubeA = box([0.5, 0.5, 0.5], [1, 1, 1]);
const cubeB = box([1, 0.5, 0.5], [1, 1, 1]);
const cubeC = box([1.5, 0.5, 0.5], [1, 1, 1]);
const cases: Case[] = [
  { id: "inside-out-cube", targets: [world("a", cubeA, { inside: true })], againstWorlds: [world("b", cubeB)], expected: 5 },
  { id: "touching-cubes", targets: [world("a", cubeA, { inside: true })], againstWorlds: [world("b", cubeC)], expected: 5 },
  { id: "loft-on-cylinder", targets: [world("t", tube(0, 1, false))], againstWorlds: [world("c", cylinder())], expected: lateral },
  { id: "left-handed-loft", targets: [world("t", mirrored(tube(0, 1, false)), { mirror: true })], againstWorlds: [world("c", mirrored(cylinder()), { mirror: true })], expected: lateral },
  { id: "loft-in-box", targets: [world("t", tube(0, 1, false))], againstWorlds: [world("b", box([0, 0, 0.25], [1, 1, 0.5]))], expected: lateral / 2 },
];
const scenarios = Object.fromEntries(
  cases.map((c) => [
    c.id,
    {
      subject: () => {
        const area = exposedArea(c.targets, c.againstWorlds, [], () => false, 1e-3);
        assert.ok(Math.abs(area - c.expected) < 0.005, `${c.id}: ${area} vs ${c.expected}`);
        return { projection: { exposedAreaM2: Math.round(area * 100) / 100 } };
      },
    },
  ]),
);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    ...scenarios,
    closedness: {
      subject: () => {
        const verdict = { cylinder: isClosed(world("c", cylinder())), openSkin: isClosed(world("t", tube(0, 1, false))), cappedTube: isClosed(world("t", tube(0, 1, true))) };
        assert.deepEqual(verdict, { cylinder: true, openSkin: false, cappedTube: true });
        return { projection: verdict };
      },
    },
  },
});
