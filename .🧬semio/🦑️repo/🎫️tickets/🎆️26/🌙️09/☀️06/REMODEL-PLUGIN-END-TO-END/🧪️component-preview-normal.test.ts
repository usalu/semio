import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, Group, Mesh, MeshBasicMaterial, Vector3 } from "three";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts";

test("component preview keeps the triangle normal consistent with a moved vertex", () => {
 const geometry = new BufferGeometry();
 geometry.setAttribute("position",new BufferAttribute(new Float32Array([0,0,0, 1,0,0, 0,1,0]),3));
 geometry.setAttribute("normal",new BufferAttribute(new Float32Array([0,0,1, 0,0,1, 0,0,1]),3));
 bindWorldComponentVertices(geometry,[10,11,12]);
 const mesh = new Mesh(geometry,new MeshBasicMaterial()), root = new Group(); root.add(mesh);
 const preview = createWorldComponentPreview([12]);
 try {
  preview.update(root,{kind:"translate",dx:0,dy:0,dz:1},[0,0,0]);
  const position=mesh.geometry.getAttribute("position"), normal=mesh.geometry.getAttribute("normal");
  const a=new Vector3().fromBufferAttribute(position,0),b=new Vector3().fromBufferAttribute(position,1),c=new Vector3().fromBufferAttribute(position,2);
  const expected=b.sub(a).cross(c.sub(a)).normalize();
  const actual=new Vector3().fromBufferAttribute(normal,0).normalize();
  expect(actual.distanceTo(expected)).toBeLessThan(1e-6);
 } finally { preview.dispose(); mesh.material.dispose(); geometry.dispose(); }
});
