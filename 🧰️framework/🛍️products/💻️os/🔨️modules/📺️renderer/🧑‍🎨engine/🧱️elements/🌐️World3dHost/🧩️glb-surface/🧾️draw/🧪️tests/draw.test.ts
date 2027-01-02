import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Group, Line, LineBasicMaterial, Mesh, MeshBasicMaterial, Points, PointsMaterial, type Object3D } from "three";
import { observeGlbDrawV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("GLB draw observations preserve the renderer context and each source hook", () => {
  const root = new Group();
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute([0, 0, 0, 1, 0, 0, 0, 1, 0], 3));
  const mesh = new Mesh(geometry, new MeshBasicMaterial()), line = new Line(geometry, new LineBasicMaterial()), points = new Points(geometry, new PointsMaterial());
  root.add(mesh, line, points);
  mesh.name = "mesh";
  line.name = "line";
  points.name = "points";
  const observations: string[] = [];
  const original = function (this: Object3D) { observations.push(this.name + ":existing"); };
  mesh.onAfterRender = original;
  const detach = observeGlbDrawV1(root, function (this: Object3D, _renderer, _scene, _camera, rendered) {
    expect(rendered.getAttribute("position").count).toBe(fixture.positions);
    observations.push(this.name + ":observed");
  });
  const draw = (object: typeof root | typeof mesh | typeof line | typeof points) => {
    const material = object instanceof Group ? mesh.material : object.material;
    object.onAfterRender(undefined as never, undefined as never, undefined as never, geometry, material, null as never);
  };
  for (const object of [root, mesh, line, points]) draw(object);
  expect(observations).toEqual(fixture.initial);
  const replacement = function (this: Object3D) { observations.push(this.name + ":replacement"); };
  mesh.onAfterRender = replacement;
  const lineObserver = line.onAfterRender;
  detach();
  detach();
  expect(line.onAfterRender).not.toBe(lineObserver);
  expect(mesh.onAfterRender).toBe(replacement);
  observations.length = 0;
  for (const object of [mesh, line, points]) draw(object);
  expect(observations).toEqual(fixture.afterDetach);
  for (const primitive of [mesh, line, points]) primitive.material.dispose();
  geometry.dispose();
});
