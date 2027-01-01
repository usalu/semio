
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Vector2, Vector3, ShapeUtils } from "three";
const root = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene";
const law = JSON.parse(readFileSync(root + "/🧪️tests/🧫️fixtures/door-preview.json", "utf8"));
const vec = (p: number[]) => new Vector3(...p as [number, number, number]);
const host = law.host.map(vec);
const normal = host[1].clone().sub(host[0]).cross(host[2].clone().sub(host[0])).normalize();
assert.deepEqual(normal.toArray(), law.lift.map((x: number) => x / 0.005));
for (const [name, area] of [["window", 1], ["parametricDoor", 2], ["authored", 2.42]] as const) {
 const ring = law[name].map((p: number[]) => new Vector2(p[0], p[2]));
 assert.ok(Math.abs(Math.abs(ShapeUtils.area(ring)) - area) < 1e-10);
 assert.equal(ShapeUtils.triangulateShape(ring, []).length, 2);
}
const lift = vec(law.lift);
for (const p of law.authored) assert.ok(Math.abs(vec(p).add(lift).dot(normal) - 0.005) < 1e-10);
assert.equal((law.window[0][0] + law.window[1][0]) / 2, 1.5);
assert.equal((law.parametricDoor[0][0] + law.parametricDoor[1][0]) / 2, 4.5);
assert.notEqual(law.targets.door, law.targets.window);
assert.equal(law.targets.door, "d" + Number(law.targets.window));
const decode = (value: string) => { if (!/^d(?:0|[1-9][0-9]*)$/.test(value)) return null; const n = Number(value.slice(1)); return n <= 0xffffffff ? n : null; };
assert.equal(decode(law.targets.door), 30);
for (const value of law.targets.invalid) assert.equal(decode(value), null);
console.log("Three.js geometry and identity fixture oracle passed");
