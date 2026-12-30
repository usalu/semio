import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { EllipseCurve, Vector2 } from "three";

const rows = JSON.parse(await readFile(process.argv[2],"utf8"));
const tau = Math.PI * 2;
const vector = coordinates => new Vector2(...coordinates);
const near = (a,b) => assert.ok(Math.abs(a-b)<1e-8,`${a} != ${b}`);
for (const row of rows) {
  const [center, first, second, start, end] = row.points.map(vector);
  const a = first.clone().sub(center);
  const left = new Vector2(-a.y,a.x).normalize();
  const requested = row.input === undefined ? undefined : Number(row.input);
  const b = requested === undefined
    ? Math.abs(second.clone().sub(center).dot(left))
    : requested <= 1 ? requested * a.length() : requested;
  const major = a.length() >= b ? a : left.clone().multiplyScalar(b);
  const minor = Math.min(a.length(),b);
  const turn = Math.atan2(major.y,major.x);
  const bearing = point => {
    const local = point.clone().sub(center).rotateAround(new Vector2(),-turn);
    return Math.atan2(local.y/minor,local.x/major.length());
  };
  const arc = new EllipseCurve(center.x,center.y,major.length(),minor,start ? bearing(start) : 0,end ? bearing(end) : tau,false,turn);
  near(major.x,row.major[0]);
  near(major.y,row.major[1]);
  near(minor/major.length(),row.ratio);
  for(const [index,sample] of row.samples.entries()) {
    const point = arc.getPoint(index/2);
    near(point.x,sample[0]);
    near(point.y,sample[1]);
  }
}
console.log(`Three.js verified ${rows.length} ellipse and arc fixtures`);
