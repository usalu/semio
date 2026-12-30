const { Vector3, Quaternion } = require("three");
const { pathToFileURL } = require("node:url");
const fs = require("node:fs");
(async () => {
  const { ConvexHull } = await import(pathToFileURL(require.resolve("three/examples/jsm/math/ConvexHull.js")));
  const cases = JSON.parse(fs.readFileSync(process.argv[2], "utf8")).cases;
  for (const c of cases) {
    const q = new Quaternion(...c.rotation).normalize();
    const origin = new Vector3(...c.translation);
    const axes = [new Vector3(1,0,0), new Vector3(0,1,0), new Vector3(0,0,1)].map(v => v.applyQuaternion(q));
    const planes = [];
    for (let i=0; i<3; i++) {
      const a = new Vector3(); a.setComponent(i, 1);
      planes.push([a, c.target[i]], [a.clone().negate(), 0]);
      planes.push([axes[i], axes[i].dot(origin) + c.part[i]], [axes[i].clone().negate(), -axes[i].dot(origin)]);
    }
    const points = [];
    for (let i=0; i<12; i++) for (let j=i+1; j<12; j++) for (let k=j+1; k<12; k++) {
      const [a,da]=planes[i], [b,db]=planes[j], [d,dd]=planes[k];
      const bc = b.clone().cross(d), det = a.dot(bc);
      if (Math.abs(det) < 1e-10) continue;
      const p = bc.multiplyScalar(da).add(d.clone().cross(a).multiplyScalar(db)).add(a.clone().cross(b).multiplyScalar(dd)).divideScalar(det);
      if (planes.every(([n,h]) => n.dot(p) <= h + 1e-8) && !points.some(v => v.distanceTo(p) < 1e-8)) points.push(p);
    }
    let volume = 0;
    if (points.length >= 4) {
      const hull = new ConvexHull().setFromPoints(points);
      const center = points.reduce((v,p) => v.add(p), new Vector3()).divideScalar(points.length);
      for (const face of hull.faces) {
        const a = face.edge.head().point.clone().sub(center);
        const b = face.edge.next.head().point.clone().sub(center);
        const d = face.edge.next.next.head().point.clone().sub(center);
        volume += Math.abs(a.dot(b.cross(d))) / 6;
      }
    }
    if (Math.abs(volume-c.volume) > 1e-7*Math.max(1,c.volume)) throw Error(`${c.name}: ${volume} != ${c.volume}`);
    console.log(c.name, volume);
  }
})();
