const fs = require("node:fs");
const { Box3, Vector3, Matrix4, Quaternion } = require("three");
const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
for (const c of fixture.cases.filter(c => !c.name.includes("oblique") && !c.name.includes("forty-five"))) {
  const box = new Box3(new Vector3(0, 0, 0), new Vector3(...c.part));
  const matrix = new Matrix4().compose(new Vector3(...c.translation), new Quaternion(...c.rotation).normalize(), new Vector3(1, 1, 1));
  box.applyMatrix4(matrix).intersect(new Box3(new Vector3(0, 0, 0), new Vector3(...c.target)));
  const size = box.getSize(new Vector3());
  const volume = size.x * size.y * size.z;
  if (Math.abs(volume - c.volume) > 1e-8) throw new Error(c.name + ": " + volume);
}
console.log("Three.js Box3 confirms all supported fixture volumes");
