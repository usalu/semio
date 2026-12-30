import { presentComponentSample } from "./present-component-sample.ts";
import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, Group, Mesh, Quaternion, Vector3 } from "three";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../🧱️instance-layers/🧬️component-preview/🟦️.ts";
import fixture from "./component-preview.json";

test("component preview moves all selected samples without changing shared geometry", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions), 3));
  bindWorldComponentVertices(geometry, fixture.vertexIds);
  const root = new Group();
  const edited = new Mesh(geometry);
  const other = new Mesh(geometry);
  root.add(edited);
  const preview = createWorldComponentPreview(fixture.selected);
  const [dx, dy, dz] = fixture.translation;
  presentComponentSample(preview, root, { kind: "translate", dx: dx!, dy: dy!, dz: dz! }, [0, 0, 0]);
  expect(Array.from(edited.geometry.getAttribute("position").array)).toEqual(fixture.expected);
  expect(Array.from(other.geometry.getAttribute("position").array)).toEqual(fixture.positions);
  presentComponentSample(preview, root, null, [0, 0, 0]);
  expect(Array.from(edited.geometry.getAttribute("position").array)).toEqual(fixture.positions);
  preview.dispose();
  expect(edited.geometry).toBe(geometry);
});

test("component preview applies absolute world rotation around the pivot", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array([1, 0, 0]), 3));
  bindWorldComponentVertices(geometry, [7]);
  const root = new Group();
  root.position.set(3, 0, 0);
  root.rotation.z = Math.PI / 2;
  const mesh = new Mesh(geometry);
  root.add(mesh);
  root.updateMatrixWorld(true);
  const originalWorld = new Vector3(1, 0, 0).applyMatrix4(mesh.matrixWorld);
  const rotation = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), Math.PI / 2);
  const expected = originalWorld.clone().applyQuaternion(rotation);
  const preview = createWorldComponentPreview([7]);
  presentComponentSample(preview, root, { kind: "rotate", qx: rotation.x, qy: rotation.y, qz: rotation.z, qw: rotation.w }, [0, 0, 0]);
  const actual = new Vector3().fromBufferAttribute(mesh.geometry.getAttribute("position"), 0).applyMatrix4(mesh.matrixWorld);
  expect(actual.distanceTo(expected)).toBeLessThan(1e-6);
  preview.dispose();
});
