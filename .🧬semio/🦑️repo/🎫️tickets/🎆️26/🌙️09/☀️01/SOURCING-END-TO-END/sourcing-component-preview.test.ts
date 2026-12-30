import { test, expect, mock } from "bun:test";
import * as three from "three";
import { BufferAttribute, BufferGeometry, Group, Mesh, MeshBasicMaterial, Vector3 } from "three";
import cases from "./sourcing-component-preview-cases.json";
mock.module("@semio-tech/ui-react", () => ({ ...three, ThreeSphere: three.Sphere }));
const { presentComponentSample } = await import("./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/present-component-sample.ts");
const { bindWorldComponentVertices, createWorldComponentPreview } = await import("./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts");

test("isolates selected vertices with a three vector oracle and restores shared geometry", () => {
 const geometry = new BufferGeometry(); geometry.setAttribute("position", new BufferAttribute(new Float32Array(cases.vertices), 3));
 bindWorldComponentVertices(geometry, cases.ids);
 const mesh = new Mesh(geometry, new MeshBasicMaterial()), root = new Group(); root.add(mesh);
 const preview = createWorldComponentPreview(cases.selected);
 presentComponentSample(preview, root, { kind: "translate", dx: cases.translation[0]!, dy: cases.translation[1]!, dz: cases.translation[2]! }, [0,0,0]);
 const oracle = new Vector3(...cases.vertices.slice(0,3) as [number,number,number]).add(new Vector3(...cases.translation as [number,number,number])).toArray().concat(cases.vertices.slice(3));
 expect(oracle).toEqual(cases.expected);
 expect(Array.from(mesh.geometry.getAttribute("position").array)).toEqual(cases.expected);
 expect(Array.from(geometry.getAttribute("position").array)).toEqual(cases.vertices);
 presentComponentSample(preview, root, null, [0,0,0]); expect(Array.from(mesh.geometry.getAttribute("position").array)).toEqual(cases.vertices);
 preview.dispose(); expect(mesh.geometry).toBe(geometry);
});

test("world-space rotation and scale respect transformed instances and restart from original positions", () => {
 const geometry = new BufferGeometry(); geometry.setAttribute("position", new BufferAttribute(new Float32Array([1,0,0, 0,1,0]), 3)); bindWorldComponentVertices(geometry, [7,8]);
 const root = new Group(); root.position.set(3,4,0); root.rotation.z = Math.PI / 2; const mesh = new Mesh(geometry, new MeshBasicMaterial()); root.add(mesh); root.updateWorldMatrix(true,true);
 const preview = createWorldComponentPreview([7]); const pivot: [number,number,number] = [3,4,0];
 const rotation = new three.Quaternion().setFromAxisAngle(new Vector3(0,0,1), Math.PI / 2);
 presentComponentSample(preview, root, { kind: "rotate", qx: rotation.x, qy: rotation.y, qz: rotation.z, qw: rotation.w }, pivot);
 const expected = mesh.worldToLocal(new Vector3(3,5,0).sub(new Vector3(...pivot)).applyQuaternion(rotation).add(new Vector3(...pivot)));
 let actual = mesh.geometry.getAttribute("position"); expect(actual.getX(0)).toBeCloseTo(expected.x); expect(actual.getY(0)).toBeCloseTo(expected.y); expect(actual.getX(1)).toBe(0); expect(actual.getY(1)).toBe(1);
 presentComponentSample(preview, root, { kind: "scale", sx: 2, sy: 3, sz: 1 }, pivot);
 const scaled = mesh.worldToLocal(new Vector3(3,5,0).sub(new Vector3(...pivot)).multiply(new Vector3(2,3,1)).add(new Vector3(...pivot)));
 actual = mesh.geometry.getAttribute("position"); expect(actual.getX(0)).toBeCloseTo(scaled.x); expect(actual.getY(0)).toBeCloseTo(scaled.y);
 preview.dispose(); expect(mesh.geometry).toBe(geometry);
});
