/** 📋️ The clip contract of the beach volleyball player measured from the asset: per clip the duration, the events (toss release, take-off, ball
 * contact, landing), the position of the contact anchor at the ball contact relative to the root (forward, height, left) and the forward travel
 * of the hips over the clip, as JSON and as a Markdown table. repo tools exec bun -- contract.ts <asset.json> */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const a = (await Bun.file(process.argv[2]!).json()).asset;
const f = (x: number | undefined, d = 2) => (x === undefined ? "–" : x.toFixed(d));
const rows: any[] = [];
for (const clip of a.clips) {
  const at = (t: number) => evaluate(a, { kind: "clip", clip: clip.id, timeS: t } as any, { kind: "scale", scale: { denominator: 50 } } as any) as any;
  const hit = clip.events.find((e: any) => e.kind === "motion" && e.title.en.startsWith("Ball contact"));
  const release = clip.events.find((e: any) => e.kind === "motion" && /leaves the (tossing|holding) hand/.test(e.title.en));
  const takeoff = clip.events.find((e: any) => e.kind === "contact-off"), landing = clip.events.find((e: any) => e.kind === "contact-on" && e.title.en === "Landing");
  const end = at(clip.loop ? 0 : clip.durationS - 1e-6), start = at(0);
  const row: any = { id: clip.id, durationS: clip.durationS, loop: clip.loop, releaseS: release?.t, takeoffS: takeoff?.t, contactS: hit?.t, landingS: landing?.t, anchor: hit?.target, travelM: clip.loop ? (clip.rootMotion === "plant" ? clip.advanceM : 0) : end.bones["pelvis"].frame.o.x - start.bones["pelvis"].frame.o.x };
  if (hit) { const st = at(hit.t), p = st.anchors[hit.target]; row.forwardM = p.at.x; row.heightM = p.at.y; row.leftM = p.z; row.hipM = st.bones["pelvis"].frame.o.y; }
  rows.push(row);
}
console.log("| clip | duration s | loop | release s | take-off s | contact s | landing s | contact anchor | forward m | height m | left m | travel m |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
for (const x of rows) console.log(`| \`${x.id}\` | ${f(x.durationS, 3)} | ${x.loop ? "yes" : "no"} | ${f(x.releaseS)} | ${f(x.takeoffS)} | ${f(x.contactS, 3)} | ${f(x.landingS, 3)} | ${x.anchor ? `\`${x.anchor}\`` : "–"} | ${f(x.forwardM)} | ${f(x.heightM)} | ${f(x.leftM)} | ${f(x.travelM)} |`);
console.log(JSON.stringify(rows.map((x) => Object.fromEntries(Object.entries(x).map(([k, v]) => [k, typeof v === "number" ? Math.round(v * 1000) / 1000 : v])))));
