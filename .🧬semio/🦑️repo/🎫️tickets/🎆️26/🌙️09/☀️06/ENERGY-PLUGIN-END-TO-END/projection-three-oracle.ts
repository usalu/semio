import Ajv2020 from "ajv/dist/2020.js";
import {Vector3, Box3} from "three";
import {readFileSync} from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./projection-fixture.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./projection-fixture.schema.json", import.meta.url), "utf8"));
const valid = new Ajv2020().compile(schema);
if (!valid(fixture)) throw Error(JSON.stringify(valid.errors));
const {cases} = fixture;
for (const row of cases) {
  const box = new Box3().setFromPoints(row.polygon.map((point: number[]) => new Vector3(...point as [number, number, number])));
  const [x0, x1, z0, z1] = [box.min.x, box.max.x, box.min.z, box.max.z];
  const expected = [];
  if (row.overhang > 0) expected.push([[x0,0,z1+.2],[x0,-row.overhang,z1+.2],[x1,-row.overhang,z1+.2],[x1,0,z1+.2]]);
  if (row.fin > 0) for (const x of [x0-.2,x1+.2]) expected.push([[x,0,z0],[x,0,z1],[x,-row.fin,z1],[x,-row.fin,z0]]);
  if (expected.length !== row.expected.length || expected.some((ring, i) => ring.some((point, j) => point.some((v, k) => Math.abs(v - row.expected[i][j][k]) > 1e-10)))) throw Error(row.id);
  console.log(`${row.id} PASS`);
}
