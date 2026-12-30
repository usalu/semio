import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import * as THREE from "three";
const {cases}=JSON.parse(readFileSync(new URL("./icon-frustum-proposed.json",import.meta.url),"utf8"));
for(const row of cases){
 const low=new THREE.Vector3().fromArray(row.minimum), high=new THREE.Vector3().fromArray(row.maximum), center=low.clone().add(high).multiplyScalar(.5), radius=low.distanceTo(high)/2;
 const distance=row.projection==="orthographic" ? 30000 : 1.25*radius/Math.sin(25*Math.PI/180);
 const camera=row.projection==="orthographic" ? new THREE.OrthographicCamera(-1.25*radius,1.25*radius,1.25*radius,-1.25*radius,.1,2*distance) : new THREE.PerspectiveCamera(50,1,.1,2*distance);
 camera.up.set(0,0,1);camera.position.copy(center).add(new THREE.Vector3(0,-distance,0));camera.lookAt(center);camera.updateProjectionMatrix();camera.updateMatrixWorld(true);
 const contains=(far:number)=>{camera.far=far;camera.updateProjectionMatrix();const f=new THREE.Frustum().setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse));return [low.x,high.x].every(x=>[low.y,high.y].every(y=>[low.z,high.z].every(z=>f.containsPoint(new THREE.Vector3(x,y,z)))));};
 assert(contains(2*distance),row.id);assert(!contains(10000),row.id);console.log(row.id,"sufficient far",2*distance);
}
