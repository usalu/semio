/** 🩻️ Stick-figure strip of a clip for motion review: side view (x, y) above the front view (z, y) of evenly spaced instants, left limbs blue, right limbs red, with the floor line, the hip-relative
 * frame and the ball anchors as dots. bun stick.ts <asset.json> <clip> <out.png> [frames=12] [t0] [t1] */
import sharp from "../../../../../../../../../node_modules/sharp/lib/index.js";
import { sampleClip } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
const [file, clipId, out, nArg, t0Arg, t1Arg] = process.argv.slice(2);
const a = (await Bun.file(file!).json()).asset;
const clip = a.clips.find((c: any) => c.id === clipId);
const n = Number(nArg ?? 12), t0 = Number(t0Arg ?? 0), t1 = Number(t1Arg ?? clip.durationS - (clip.loop ? clip.durationS / n : 0));
const W = 170, H = 330, K = 100, cols = Math.min(n, 12), rows = Math.ceil(n / cols);
let svg = "";
for (let i = 0; i < n; i++) {
  const t = n === 1 ? t0 : t0 + ((t1 - t0) * i) / (n - 1);
  const s: any = sampleClip(a, clip, t);
  const fr: any = solveChain(a.rig, s.offsets, s.root);
  const hip = fr["pelvis"].frame.o, ox = (i % cols) * W + W / 2, oy = Math.floor(i / cols) * (2 * H) + H - 12;
  const P = (p: number[], front: boolean) => [ox + (front ? -(p[2]! - hip[2]) : p[0]! - hip[0]) * K, oy + (front ? H : 0) - p[1]! * K];
  for (const front of [false, true]) {
    const y0 = oy + (front ? H : 0);
    svg += `<line x1="${ox - W / 2 + 4}" y1="${y0}" x2="${ox + W / 2 - 4}" y2="${y0}" stroke="#999" stroke-width="1"/>`;
    for (const b of a.rig.bones) {
      if (b.lengthM < 0.02 || b.id.startsWith("hip-") || b.id.startsWith("clavicle") || b.id.startsWith("ilium")) continue;
      const f = fr[b.id].frame, tip = [f.o[0] + f.u[0] * b.lengthM, f.o[1] + f.u[1] * b.lengthM, f.o[2] + f.u[2] * b.lengthM];
      const [x1, y1] = P(f.o, front), [x2, y2] = P(tip, front);
      const col = b.id.endsWith("-l") ? "#1b6fd1" : b.id.endsWith("-r") ? "#d1331b" : "#222";
      svg += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${col}" stroke-width="${b.id.startsWith("head") ? 9 : 3}" stroke-linecap="round"/>`;
    }
    for (const side of ["l", "r"]) { const s1 = fr[`upper-arm-${side}`].frame.o, s2 = fr["chest"].frame, top = [s2.o[0] + s2.u[0] * 0.26, s2.o[1] + s2.u[1] * 0.26, s2.o[2] + s2.u[2] * 0.26]; const [x1, y1] = P(s1, front), [x2, y2] = P(top, front); svg += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="#555" stroke-width="2"/>`; const h1 = fr[`thigh-${side}`].frame.o; const [x3, y3] = P(h1, front), [x4, y4] = P(hip, front); svg += `<line x1="${x3}" y1="${y3}" x2="${x4}" y2="${y4}" stroke="#555" stroke-width="2"/>`; }
    for (const an of a.anchors.filter((x: any) => x.kind === "attachment" && x.id.startsWith("contact-"))) { const f = fr[an.bone].frame, p = [0, 1, 2].map((k) => f.o[k] + an.x * f.u[k] + an.y * f.v[k] + (an.z ?? 0) * f.w[k]); const [x1, y1] = P(p, front); svg += `<circle cx="${x1}" cy="${y1}" r="${an.id === "contact-hands" ? 10.5 : 2.4}" fill="${an.id === "contact-hands" ? "none" : "#0a0"}" stroke="#0a0"/>`; }
  }
  svg += `<text x="${ox - W / 2 + 6}" y="${oy - H + 26}" font-size="13" font-family="sans-serif">${t.toFixed(2)}s x${hip[0].toFixed(2)} y${hip[1].toFixed(2)} ${s.contacts.length ? "" : "air"}</text>`;
}
const full = `<svg xmlns="http://www.w3.org/2000/svg" width="${cols * W}" height="${rows * 2 * H}"><rect width="100%" height="100%" fill="#fff"/>${svg}</svg>`;
await sharp(Buffer.from(full)).png().toFile(out!);
console.log(out);
