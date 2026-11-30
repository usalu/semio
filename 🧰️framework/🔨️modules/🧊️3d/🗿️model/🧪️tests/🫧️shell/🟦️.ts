/** 🫧️ The outline shell: every hull vertex is its base vertex pushed `offset` along the smoothed direction, positions shared across a crease stay shared, so the hull of every solid is closed and oriented (every edge of exactly two hull triangles) and wound inward, while the hull pushed along each vertex's own normal leaves gaps at the creases of boxy solids. Cross-checked with trimesh (watertight, winding, signed volume, angle-weighted vertex normals) in the locked uv oracle group.
 * @see ../../🔺️tessellation/🟦️.ts
 * @see ../../🧫️fixtures/🫧️shell/🔣️.json — the solids */
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { meshIntegrity, shellOf, smoothedNormals, tessellateSolid } from "../../🟦️.ts";
import type { Quality, Solid } from "../../🧬️schema/🟦️.ts";
import { fixture } from "../🧰️support/🟦️.ts";
import { pythonOracle } from "../🧰️support/🐍️oracle/🟦️.ts";

type Case = { name: string; solid: Solid; creased: boolean };
type Found = { hullWatertight: boolean; hullWindingConsistent: boolean; hullVolume: number; naiveWatertight: boolean; directionError: number };

const data = fixture<{ quality: Quality; offsetM: number; solids: Case[] }>("🫧️shell");
const ORACLE = fileURLToPath(new URL("./🐍️.py", import.meta.url));

const parts = data.solids.map((c) => {
  const base = tessellateSolid(c.solid, data.quality);
  const hull = shellOf(base, data.offsetM);
  const naive = base.positions.map((v, i) => v + base.normals[i]! * data.offsetM);
  return { c, base, hull, naive };
});

const oracle = pythonOracle<Record<string, Found>>(ORACLE, { cases: parts.map((p) => ({ name: p.c.name, positions: p.base.positions, indices: p.base.indices, offset: data.offsetM, hull: { positions: p.hull.positions, indices: p.hull.indices }, naive: p.naive })) });

describe("🫧️ shellOf", () => {
  for (const { c, base, hull, naive } of parts) {
    it(`${c.name}: the hull vertex is the base vertex plus the smoothed normal times the offset, and trimesh's angle-weighted vertex normal agrees (the kernel's polynomial angle is within 1e-5 rad)`, () => {
      const direction = smoothedNormals(base);
      for (let i = 0; i < base.positions.length; i++) expect(Math.abs(hull.positions[i]! - base.positions[i]! - direction[i]! * data.offsetM)).toBeLessThan(1e-12);
      for (let i = 0; i < base.positions.length; i += 3) expect(Math.hypot(direction[i]!, direction[i + 1]!, direction[i + 2]!)).toBeCloseTo(1, 9);
      expect(oracle[c.name]!.directionError).toBeLessThan(1e-4 * data.offsetM);
    });

    it(`${c.name}: the hull is watertight and wound inward (every edge in exactly two triangles), as trimesh judges`, () => {
      const m = meshIntegrity(hull.positions, hull.indices);
      expect(m.closed).toBe(true);
      expect(m.manifold).toBe(true);
      expect(m.oriented).toBe(true);
      expect(m.openEdges).toBe(0);
      expect(m.signedVolume).toBeLessThan(0);
      const t = oracle[c.name]!;
      expect(t.hullWatertight, "trimesh watertight").toBe(true);
      expect(t.hullWindingConsistent, "trimesh winding consistent").toBe(true);
      expect(t.hullVolume, "trimesh signed volume").toBeLessThan(0);
      expect(Math.abs(t.hullVolume - m.signedVolume)).toBeLessThanOrEqual(1e-9 * Math.max(1, Math.abs(m.signedVolume)));
    });

    it(`${c.name}: the hull keeps the triangles of the base reversed and the normals negated`, () => {
      expect(hull.indices.length).toBe(base.indices.length);
      for (let t = 0; t < base.indices.length; t += 3) expect([hull.indices[t]!, hull.indices[t + 1]!, hull.indices[t + 2]!]).toEqual([base.indices[t]!, base.indices[t + 2]!, base.indices[t + 1]!]);
      for (let i = 0; i < base.normals.length; i++) expect(hull.normals[i]).toBe(-base.normals[i]!);
    });

    it(`${c.name}: a hull pushed along each vertex's own normal is ${c.creased ? "open at the creases (the gap the smoothing closes)" : "closed already"}`, () => {
      const naiveHull = { positions: naive, indices: hull.indices };
      expect(meshIntegrity(naiveHull.positions, naiveHull.indices).closed).toBe(!c.creased);
      expect(oracle[c.name]!.naiveWatertight, "trimesh watertight").toBe(!c.creased);
    });
  }
});
