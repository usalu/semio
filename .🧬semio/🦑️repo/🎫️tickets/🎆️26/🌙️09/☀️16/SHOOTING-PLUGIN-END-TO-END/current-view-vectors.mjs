import { readFileSync, writeFileSync } from "node:fs";
import { OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
const p = process.argv[2], d = JSON.parse(readFileSync(p, "utf8"));
const build = (pose, { width, height }) => {
  const camera = pose.projection === "orthographic" ? new OrthographicCamera(width / -2, width / 2, height / 2, height / -2, 0.1, 10000) : new PerspectiveCamera(pose.fov, width / height, 0.1, 10000);
  camera.up.fromArray(pose.up); camera.position.fromArray(pose.position); camera.lookAt(...pose.target); camera.zoom = pose.zoom; camera.updateProjectionMatrix(); camera.updateMatrixWorld(true); return camera;
};
for (const row of d.projections) {
  const s = Math.min(row.canvas.width / row.sheet.width, row.canvas.height / row.sheet.height);
  row.shot.zoom = row.view.projection === "orthographic" ? row.view.zoom / s : row.view.zoom * row.canvas.height / (row.sheet.height * s);
  const shot = build(row.shot, row.sheet);
  row.frame = row.points.map(point => { const v = new Vector3(...point).project(shot); return [Number(v.x.toFixed(12)), Number(v.y.toFixed(12))]; });
}
writeFileSync(p, JSON.stringify(d, null, 2) + "\n");
