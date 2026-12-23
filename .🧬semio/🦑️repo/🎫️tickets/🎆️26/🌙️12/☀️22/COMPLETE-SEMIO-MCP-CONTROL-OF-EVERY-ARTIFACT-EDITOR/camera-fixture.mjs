/** 🎥️ Writes the view camera oracle of the norm viewport with three.js. Run from the repository root. */
import { createRequire } from 'node:module';
import { writeFileSync } from 'node:fs';
const { Vector3 } = createRequire(process.cwd() + '/package.json')('three');
const pose = { position: [10, -4, 7], target: [2, 1, 1] };
const cases = [
  { yaw: 0, pitch: 0, panX: 0, panY: 0, zoom: 1 },
  { yaw: 90, pitch: 0, panX: 0, panY: 0, zoom: 1 },
  { yaw: 0, pitch: 20, panX: 0, panY: 0, zoom: 1 },
  { yaw: -35, pitch: -15, panX: 0.1, panY: -0.2, zoom: 2 },
  { yaw: 0, pitch: 170, panX: 0, panY: 0, zoom: 0.5 },
].map((view) => {
  const offset = new Vector3(...pose.position).sub(new Vector3(...pose.target));
  const distance = offset.length();
  const heading = Math.atan2(offset.y, offset.x) + (view.yaw * Math.PI) / 180;
  const limit = (89.9 * Math.PI) / 180;
  const start = Math.asin(offset.z / distance);
  const elevation = Math.min(limit, Math.max(-limit, start + (view.pitch * Math.PI) / 180));
  const right = new Vector3(-Math.sin(heading), Math.cos(heading), 0);
  const direction = offset.clone().normalize().applyAxisAngle(new Vector3(0, 0, 1), (view.yaw * Math.PI) / 180).applyAxisAngle(right, -(elevation - start));
  const up = direction.clone().cross(right);
  const target = new Vector3(...pose.target).addScaledVector(right, view.panX * distance).addScaledVector(up, view.panY * distance);
  const position = target.clone().addScaledVector(direction, distance / view.zoom);
  return { ...view, position: position.toArray(), target: target.toArray() };
});
writeFileSync('✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/🧪️tests/🧫️fixtures/🎥️view-camera.json', JSON.stringify({ pose, cases }, null, 2) + '\n');
