import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const modelling = resolve(world, "📏️modelling");
const require = createRequire(resolve(world, "🧪️tests/🧩️component/section-and-edges.test.ts"));
const { BoxGeometry, InstancedMesh, Line3, Matrix4, Mesh, MeshBasicMaterial, Plane, Texture, Vector3 } = require("three");
const { syncWorld3dSectionStencilPass, world3dSectionStencilPass } = await import(resolve(modelling, "section-source-stencil.ts"));
const { world3dUniformSectionOpacity } = await import(resolve(modelling, "section-uniform-opacity.ts"));
const fixture = await Bun.file(resolve(world, "🧪️tests/🧩️component/section-instances.json")).json();

test("stencil passes share the source geometry and refresh the actual transformed instances", () => {
  const mesh = new InstancedMesh(new BoxGeometry(...fixture.box), new MeshBasicMaterial(), fixture.instances.length);
  mesh.position.fromArray(fixture.parent);
  fixture.instances.forEach((offset: number[], index: number) => mesh.setMatrixAt(index, new Matrix4().makeTranslation(...offset)));
  mesh.count = fixture.count;
  const pass = world3dSectionStencilPass(mesh, new MeshBasicMaterial());
  mesh.add(pass);
  mesh.updateMatrixWorld(true);
  expect(pass.geometry).toBe(mesh.geometry);
  expect(pass.instanceMatrix).toBe(mesh.instanceMatrix);
  expect(pass.count).toBe(fixture.count);
  const local = new Matrix4();
  pass.getMatrixAt(1, local);
  const position = new Vector3().setFromMatrixPosition(local.premultiply(pass.matrixWorld));
  expect(position.toArray()).toEqual(fixture.parent.map((coordinate: number, axis: number) => coordinate + fixture.instances[1][axis]));
  mesh.count = 0;
  syncWorld3dSectionStencilPass(mesh, pass);
  expect(pass.count).toBe(0);
});

test("section only copies uniform opacity from visible solid materials", () => {
  const geometry = new BoxGeometry(...fixture.box);
  const translucent = new MeshBasicMaterial({ transparent: true, opacity: 0.4 });
  const hidden = new MeshBasicMaterial({ visible: false });
  const solid = new Mesh(geometry, [translucent, hidden]);
  expect(world3dUniformSectionOpacity([])).toBeNull();
  expect(world3dUniformSectionOpacity([solid])).toBe(translucent.opacity);
  expect(world3dUniformSectionOpacity([solid, new Mesh(geometry, new MeshBasicMaterial())])).toBeNull();
  translucent.alphaMap = new Texture();
  expect(world3dUniformSectionOpacity([solid])).toBeNull();
});

test("the section outline includes only the active Three instances that cross the plane", async () => {
  const { world3dSectionOutline } = await import(resolve(modelling, "🟦️.tsx"));
  const geometry = new BoxGeometry(...fixture.box);
  const mesh = new InstancedMesh(geometry, new MeshBasicMaterial(), fixture.instances.length);
  mesh.position.fromArray(fixture.parent);
  fixture.instances.forEach((offset: number[], index: number) => mesh.setMatrixAt(index, new Matrix4().makeTranslation(...offset)));
  mesh.count = fixture.count;
  mesh.updateMatrixWorld(true);
  const plane = new Plane(new Vector3().fromArray(fixture.plane.normal), fixture.plane.constant);
  const positions = geometry.getAttribute("position");
  const matrix = new Matrix4();
  const expected: number[] = [];
  for (let instance = 0; instance < mesh.count; instance++) {
    mesh.getMatrixAt(instance, matrix);
    matrix.premultiply(mesh.matrixWorld);
    for (let at = 0; at < geometry.index.count; at += 3) {
      const corners = [0, 1, 2].map(offset => new Vector3().fromBufferAttribute(positions, geometry.index.getX(at + offset)).applyMatrix4(matrix));
      const hits = corners.flatMap((start, index) => {
        const hit = plane.intersectLine(new Line3(start, corners[(index + 1) % 3]), new Vector3());
        return hit ? hit.toArray() : [];
      });
      if (hits.length === 6) expected.push(...hits);
    }
  }
  expect(expected.length).toBeGreaterThan(0);
  expect(world3dSectionOutline([mesh], plane)).toEqual(Float32Array.from(expected));
  mesh.count = 0;
  expect(world3dSectionOutline([mesh], plane)).toHaveLength(0);
});
