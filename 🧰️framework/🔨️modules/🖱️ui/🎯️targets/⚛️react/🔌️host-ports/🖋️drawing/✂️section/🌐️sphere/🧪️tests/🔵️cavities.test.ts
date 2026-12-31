import { expect, test } from "bun:test";
import { Matrix4, OrthographicCamera, ShapeUtils, SphereGeometry, Vector2 } from "three";
import { cutSection, sectionFrame } from "../../../../✂️section-cut/🟦️.ts";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import { bakeModel } from "../../../🧊️model/🟦️.ts";
import type { SectionView } from "../../📐️conic/🟦️.ts";
import { sphericalCavityCap, type SphereCavitySection } from "../cavities.ts";
import fixture from "./🔵️cavities.json";

const shells: SphereCavitySection["shells"] = fixture.shells.map(({ center: [x, y, z], radius }) => ({ center: [x!, y!, z!], radius }));
const corners: number[] = [];
for (const { center, radius } of shells) {
  const mesh = new SphereGeometry(radius, 80, 48).translate(...center);
  const position = mesh.getAttribute("position"), indices = mesh.getIndex()!;
  for (let i = 0; i < indices.count; i++) {
    const index = indices.getX(i);
    corners.push(position.getX(index), position.getY(index), position.getZ(index));
  }
  mesh.dispose();
}
const owners = Array<number>(corners.length / 9).fill(0);
const width = fixture.viewport, height = width;
const camera = new OrthographicCamera(-5, 5, 5, -5, 0.1, 100);
camera.position.set(0, 0, 15);
camera.lookAt(0, 0, 0);
camera.updateMatrixWorld();
const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);

test("sphere cavity caps refine disjoint off-center holes against the Three geometry", async () => {
  for (const row of fixture.planes) {
    const plane = { origin: [0, 0, row.height], normal: [0, 0, 1], hatch: "solid" } as const;
    const cut = cutSection(plane, corners, owners);
    const body = { ...cut.bodies[0]!, slot: 0, material: 0 };
    expect(body.loops.length).toBe(row.loops);
    const slices = new Slices();
    const model = await bakeModel([], slices);
    const view: SectionView = {
      section: plane, camera, primitives: [], width, height, slices,
      model: { ...model, section: { ...cut, frame: sectionFrame(plane), bodies: [body], united: new Map() } },
    };
    const section = await sphericalCavityCap(view, projection, body, { shells, maxAngle: fixture.angle });
    expect(section?.loops.length).toBe(row.loops);
    const triangleArea = section!.triangles.reduce((sum, triangle) =>
      sum + Math.abs(ShapeUtils.area(triangle.map(([x, y]) => new Vector2(x, y)))), 0);
    const area = shells.reduce((sum, { center, radius }, index) =>
      sum + (index ? -1 : 1) * Math.PI * Math.max(0, radius ** 2 - (row.height - center[2]) ** 2), 0);
    expect(Math.abs(triangleArea - area)).toBeLessThan(0.13);
    const falsified = { shells: [{ center: [0, 1, 0] as const, radius: 4 }, ...shells.slice(1)], maxAngle: fixture.angle };
    expect(await sphericalCavityCap(view, projection, body, falsified)).toBeUndefined();
  }
});
