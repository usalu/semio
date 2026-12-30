import { expect, test } from "bun:test";
import { Box3, Matrix4, Vector3 } from "three";
import { resolve } from "node:path";
const { previewProjection } = await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts"));
import vector from "./ifc-camera-presets.json";
test("independent Three.js corner projection matches the viewport for wide and tall frames", () => {
 const box = new Box3(new Vector3(0,0,0),new Vector3(...vector.sizeMetres as [number,number,number]));
 const center=box.getCenter(new Vector3()), radius=box.getSize(new Vector3()).length()/2;
 const camera={yaw:-0.2,pitch:0.3,zoom:1,panX:0,panY:0};
 const matrix=new Matrix4().makeRotationX(-camera.pitch).multiply(new Matrix4().makeRotationZ(camera.yaw));
 for(const [width,height] of [[1200,500],[500,1200]]) {
  const projection=previewProjection({camera,width,height,view:{center:center.toArray() as [number,number,number],radius}});
  for(const x of [box.min.x,box.max.x]) for(const y of [box.min.y,box.max.y]) for(const z of [box.min.z,box.max.z]) {
   const rotated=new Vector3(x,y,z).sub(center).applyMatrix4(matrix).multiplyScalar(Math.min(width,height)*0.35/radius);
   const actual=projection.project([x,y,z]);
   expect(actual[0]).toBeCloseTo(width/2+rotated.x,9);
   expect(actual[1]).toBeCloseTo(height/2-rotated.z,9);
   expect(actual[0]).toBeGreaterThan(0); expect(actual[0]).toBeLessThan(width);
   expect(actual[1]).toBeGreaterThan(0); expect(actual[1]).toBeLessThan(height);
  }
 }
});
