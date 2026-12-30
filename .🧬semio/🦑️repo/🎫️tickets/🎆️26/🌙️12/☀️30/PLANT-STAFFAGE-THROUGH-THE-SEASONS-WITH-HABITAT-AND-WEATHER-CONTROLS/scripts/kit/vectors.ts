/** 🧫️ Language-agnostic vectors of the kit's geometry for `check.py`: `node vectors.ts <out.json>` writes cases of {@link facing} (frame, directions, quaternion), {@link exit} (ellipsoid, ray, distance), {@link turn} and {@link rnd}.
 * @see ./check.py — the same numbers from scipy and numpy */
import { writeFileSync } from "node:fs";
import { exit, facing, rnd, sway, turn, unit, cross, square, type Frame, type Mass, type Vec } from "./🟦️.ts";

const v = (key: string): Vec => [sway(`${key}/x`), sway(`${key}/y`), sway(`${key}/z`)];
const cases = Array.from({ length: 40 }, (_, i) => {
  const u = unit(v(`u${i}`));
  const side = square(u, v(`s${i}`));
  const frame: Frame = { o: v(`o${i}`), u, v: side, w: cross(u, side) };
  const [x, y] = [unit(v(`x${i}`)), v(`y${i}`)];
  const a0 = unit(v(`a${i}`));
  const a1 = square(a0, v(`b${i}`));
  const mass: Mass = { id: "m", bone: "b", material: "m", centre: v(`c${i}`), axes: [a0, a1, cross(a0, a1)], radii: [0.5 + rnd(`r0${i}`), 0.5 + rnd(`r1${i}`), 0.5 + rnd(`r2${i}`)] };
  const d = unit(v(`d${i}`));
  const angle = sway(`t${i}`) * 3;
  return { frame, x, y, quaternion: facing(frame, x, y), mass, direction: d, exit: exit(mass, mass.centre, d), axis: a0, angle, turned: turn(x, a0, angle) };
});
writeFileSync(process.argv[2]!, JSON.stringify({ rnd: ["ash", "ash/1", "kanzan/lobe-001/3"].map((key) => ({ key, value: rnd(key) })), cases }));
console.log(process.argv[2], cases.length, "cases");
