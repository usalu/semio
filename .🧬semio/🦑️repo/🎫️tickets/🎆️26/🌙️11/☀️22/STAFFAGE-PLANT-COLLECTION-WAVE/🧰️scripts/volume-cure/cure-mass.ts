/** ⚖️ A foliage mass whose centre of mass was stated beside its foliage: the mass sphere of the bone showed outside the body. The centre of mass is moved in the plane of its bone, in steps of 5 mm towards the centre of the nearest foliage solid of that bone at 1:50, until the sphere lies inside the foliage of the bone; the bone states the new centre and the mass sphere of every scale stands there. Usage: bun cure-mass.ts <slug> <bone> --out <json> [--in <json>]
 * @see ./lib.ts */
import { add, catalogFile, cross, dot, len, mul, pointsOf, read, sub, toLocal, toWorld, worldOf, write, type Frame, type Json, type V3 } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const [slug, boneId] = [args[0]!, args[1]!];
const { doc, indent } = read(flag("--in") ?? catalogFile(slug));
const asset = doc.asset;
const { worlds, frames } = worldOf(asset, 50);
const frame = (frames as Record<string, Frame>)[boneId]!;
const lobes = worlds.filter((w) => w.bone === boneId).map((w) => {
  const p = pointsOf(w);
  const c = mul(p.reduce((t, q) => add(t, q), [0, 0, 0] as V3), 1 / p.length);
  const planes = Array.from({ length: w.indices.length / 3 }, (_, k) => { const [a, b, e] = [p[w.indices[k * 3]!]!, p[w.indices[k * 3 + 1]!]!, p[w.indices[k * 3 + 2]!]!]; const n = cross(sub(b, a), sub(e, a)); const l = len(n); return { n: mul(n, 1 / l), at: a }; }).filter((f) => Number.isFinite(f.n[0]));
  const sign = planes.reduce((s, f) => s + Math.sign(dot(sub(c, f.at), f.n)), 0) < 0 ? 1 : -1;
  return { c, inside: (q: V3): boolean => planes.every((f) => sign * dot(sub(q, f.at), f.n) <= 1e-9) };
});
const sphere = (asset.volumes["50"].structure as Json[]).find((s) => s.id === `mass-${boneId}`)!;
const was = sphere.transform.translation as V3;
const fits = (t: V3): boolean => (sphere.vertices as V3[]).every((p) => { const q = toWorld(frame, add(p, t)); return lobes.some((l) => l.inside(q)); });
const here = toWorld(frame, was);
const target = toLocal(frame, lobes.map((l) => l.c).sort((a, b) => len(sub(a, here)) - len(sub(b, here)))[0]!);
const way: V3 = [target[0] - was[0], target[1] - was[1], 0];
const dir = mul(way, 1 / len(way));
let now = was, moved = 0;
for (; !fits(now) && moved < len(way); moved += 0.005) now = add(was, mul(dir, moved + 0.005));
if (!fits(now)) throw new Error(`the mass of ${boneId} does not fit into its foliage on the way to the nearest solid`);
now = now.map((x) => Math.round(x * 1e4) / 1e4) as V3;
const bone = (asset.rig.bones as Json[]).find((b) => b.id === boneId)!;
const before = [bone.mass.comX, bone.mass.comY];
bone.mass.comX = now[0];
bone.mass.comY = now[1];
for (const d of [50, 100, 200, 500]) {
  const s = (asset.volumes[String(d)].structure as Json[]).find((x) => x.id === `mass-${boneId}`);
  if (s === undefined) continue;
  s.transform.translation = now;
  asset.volumes[String(d)].decisions.push({
    en: `Mass of "${boneId}": its centre of mass was stated beside its foliage (${before[0]}, ${before[1]}) and its mass sphere showed outside the body; the bone now states (${now[0]}, ${now[1]}), ${(moved * 1000).toFixed(0)} mm towards the nearest foliage solid of the bone, and the sphere lies inside that foliage.`,
    de: `Masse von "${boneId}": ihr Schwerpunkt war neben ihrem Laub angegeben (${before[0]}, ${before[1]}), und ihre Massenkugel zeigte sich außerhalb des Körpers; der Knochen nennt jetzt (${now[0]}, ${now[1]}), ${(moved * 1000).toFixed(0)} mm zum nächsten Laubkörper des Knochens hin, und die Kugel liegt in diesem Laub.`,
  });
}
write(flag("--out")!, doc, indent);
console.log(`${slug} ${boneId}: centre of mass ${JSON.stringify(before)} -> ${JSON.stringify(now)} (${(moved * 1000).toFixed(0)} mm), translation was ${JSON.stringify(was)}`);
