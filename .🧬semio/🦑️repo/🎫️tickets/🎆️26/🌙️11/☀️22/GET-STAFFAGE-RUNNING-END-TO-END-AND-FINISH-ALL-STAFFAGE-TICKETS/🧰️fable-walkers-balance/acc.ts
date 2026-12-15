import { readFileSync } from "node:fs";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const clip = asset.clips.find((c: { id: string }) => c.id === process.argv[3]);
const [from, to] = [Number(process.argv[4]), Number(process.argv[5])], h = 1 / 240;
const bones = process.argv.slice(6);
for (let t = from; t <= to + 1e-9; t += h) {
  const s = [-1, 0, 1].map((k) => sampleClip(asset, clip, t + k * h));
  const dd = (f: (x: (typeof s)[0]) => number) => ((f(s[0]!) - 2 * f(s[1]!) + f(s[2]!)) / (h * h)).toFixed(2).padStart(9);
  console.log(`${t.toFixed(4)} x ${s[1]!.root.x.toFixed(6)} ${dd((x) => x.root.x)} y ${s[1]!.root.y.toFixed(6)} ${dd((x) => x.root.y)} ${bones.map((b) => `${b} ${dd((x) => (x.offsets[b]?.angleDeg ?? 0) * Math.PI / 180)}`).join(" ")} [${s[1]!.contacts.join(" ")}]`);
}
