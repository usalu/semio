import { expect, test } from "bun:test";
import { Vector3 } from "three";
import fixture from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import { readTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import cases from "./cases.json";
import { recognizeCone } from "./🟦️.ts";

test("native cone and independent Three.js surface probe", () => {
  const cone = recognizeCone(readTopology(fixture));
  expect(cone).toEqual({ frame: fixture.surfaces[0]!.frame, height: 2, radius: 1 });
  const apex = new Vector3(...cone!.frame.origin), x = new Vector3(...cone!.frame.x), y = new Vector3(...cone!.frame.y), z = new Vector3(...cone!.frame.z);
  expect(x.clone().cross(y).distanceTo(z)).toBeLessThan(1e-12);
  for (const angle of [0, Math.PI/2, Math.PI, 3*Math.PI/2]) {
    const side = apex.clone().addScaledVector(z, cone!.height).addScaledVector(x, cone!.radius*Math.cos(angle)).addScaledVector(y, cone!.radius*Math.sin(angle));
    const circle = new Vector3(Math.cos(angle), -Math.sin(angle), 0);
    expect(side.distanceTo(circle)).toBeLessThan(1e-12);
  }
});

test("rejects incomplete or inconsistent cone boundaries", () => {
  const attacks: ((b: any) => void)[] = [
    b => { b.surfaces[0].halfAngle *= 0.8; },
    b => { b.curves2[0].direction[0] = -0.5; },
    b => { b.curves2[1].origin[0] = 0.2; },
    b => { b.curves2[2].origin[0] -= 0.2; },
    b => { b.curves2[3].radius *= 0.9; },
    b => { b.curves3[1].direction[2] *= 0.9; },
    b => { b.vertices[0].position[2] += 0.1; },
    b => { b.faces[1].flipped = true; },
    b => { b.edges[0].range[1] = Math.PI; },
  ];
  for (const attack of attacks) {
    const bad = structuredClone(fixture);
    attack(bad);
    let result;
    try { result = recognizeCone(readTopology(bad)); } catch { result = undefined; }
    expect(result).toBeUndefined();
  }
});

test("shared language-neutral cases", () => {
  for (const row of cases) {
    const model: any = structuredClone(fixture);
    if (row.edit) {
      let target = model;
      for (const key of row.edit.slice(0, -2)) target = target[key as string | number];
      target[row.edit.at(-2)! as string | number] = row.edit.at(-1);
    }
    let accepted = false;
    try { accepted = !!recognizeCone(readTopology(model)); } catch {}
    expect(accepted).toBe(row.accepted);
  }
});
