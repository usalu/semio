import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Vector2 } from "three";

const read = file => readFileSync(new URL(file, import.meta.url), "utf8");
const fixture = JSON.parse(read("./world-hover-projection.fixture.json"));
const rows = JSON.parse(read("./process-actions-world.json"));
const caseSource = rows.find(row => row.name.startsWith("H0 ")).js;
const functionSource = caseSource.slice(caseSource.indexOf("function workpieceHoverPoint"), caseSource.indexOf("await h.actions()"));
const getProjection = document => new Function("document", `${functionSource}\nreturn workpieceHoverPoint;`)(document);
const { rect, camera, instance, mesh, oldCenter } = fixture;
const world = {
  j: key => key === "instancesJson" ? [instance] : [mesh],
  cam: () => camera,
  rect: () => rect,
};
const uncovered = { elementFromPoint: () => ({ closest: () => true }) };
const point = getProjection(uncovered)(world);
assert.ok(point?.every(Number.isInteger));

const renderedCamera = new PerspectiveCamera(camera.fov, rect.width / rect.height, 0.1, 100);
renderedCamera.position.fromArray(camera.position);
renderedCamera.up.fromArray(camera.up);
renderedCamera.lookAt(...camera.target);
renderedCamera.updateMatrixWorld();
const geometry = new BufferGeometry();
geometry.setAttribute("position", new Float32BufferAttribute(mesh.data.positions, 3));
geometry.setIndex(mesh.data.indices);
const renderedMesh = new Mesh(geometry, new MeshBasicMaterial());
renderedMesh.position.fromArray(instance.position);
renderedMesh.quaternion.fromArray(instance.rotation);
renderedMesh.scale.fromArray(instance.scale);
renderedMesh.updateMatrixWorld();
const ray = new Raycaster();
const hits = ([x, y]) => {
  ray.setFromCamera(new Vector2(2 * (x - rect.x) / rect.width - 1, 1 - 2 * (y - rect.y) / rect.height), renderedCamera);
  return ray.intersectObject(renderedMesh).length;
};
assert.equal(hits(oldCenter), 0);
assert.equal(hits(point), 1);
assert.equal(getProjection({ elementFromPoint: () => null })(world), null);
assert.equal(getProjection(uncovered)({ ...world, j: () => [] }), null);
console.log(JSON.stringify({ oldCenter, projectedPoint: point, oldHits: hits(oldCenter), projectedHits: hits(point) }));
