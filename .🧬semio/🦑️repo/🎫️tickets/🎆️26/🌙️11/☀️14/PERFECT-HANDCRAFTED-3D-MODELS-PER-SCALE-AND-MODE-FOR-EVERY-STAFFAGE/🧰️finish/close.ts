/** 🩹️ Replaces the raster-fitted squares of flat filled outlines by real geometry: close.ts <id | file.json> --out <file> [--scales 50,100,200] for every filled `path` shape without a `solid` hint drops the squares `seal.ts` of batch R4-P joined to it and joins the outline with its closing of radius a 32nd of the smallest feature (`close.py`, shapely), so gaps narrower than a 16th of the smallest feature (0.47 mm at 1:50, 0.009 mm on paper) between leaves that meet edge to edge are filled along their length, whatever raster a check looks with. Coordinates keep 8 digits; only the path data of those shapes is rewritten in the text of the file, every other byte is kept, and the decision `merged` of each scale says so (the gap is 0.0094 mm on paper at every scale). Prints one line per view.
 * @see ./close.py — the geometry */
import { parseArgs } from "node:util";
import { writeFileSync } from "node:fs";
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { out: { type: "string" }, scales: { type: "string" } } });
const read = readDoc(positionals[0]!);
const asset = read.doc.asset;
const jobs: { id: string; rings: number[][][]; r: number; h: number }[] = [];
const targets = new Map<string, { d: string }>();
for (const scale of (values.scales ?? "50,100,200,500").split(",")) {
  const rep = asset.representations[scale];
  if (rep?.status !== "authored") continue;
  const feature = featureOf(Number(scale));
  for (const view of ["elevation", "front", "plan"])
    for (const shape of rep.geometry[view] as { id: string; kind: string; filled: boolean; solid?: unknown; d: string }[]) {
      if (shape.kind !== "path" || shape.filled !== true || shape.solid !== undefined) continue;
      const rings = shape.d.split("M").map((part) => part.trim()).filter((part) => part !== "").map((part) => {
        if (/[CQAHVSTcqahvstlm]/u.test(part)) throw new Error(`${shape.id}: only M, L and Z are read`);
        const numbers = part.replace(/[LZ]/gu, " ").trim().split(/\s+/u).map(Number);
        return Array.from({ length: numbers.length / 2 }, (_, i) => [numbers[2 * i]!, numbers[2 * i + 1]!]);
      });
      const id = `${scale}/${view}/${shape.id}`;
      jobs.push({ id, rings, r: feature / 32, h: feature / 8 });
      targets.set(id, shape);
    }
}
const child = Bun.spawn(["uv", "run", "--with", "shapely==2.2.0", "python", `${import.meta.dir}/close.py`], { stdin: new Blob([JSON.stringify({ jobs })]), stdout: "pipe", stderr: "inherit" });
const { results } = JSON.parse(await new Response(child.stdout).text()) as { results: Record<string, { rings: number[][][]; dropped: number; kept_holes: number; bridges: number; bridge_area: number; area: number; area_before: number }> };
if ((await child.exited) !== 0) throw new Error("close.py failed");
const r8 = (n: number): number => Math.round(n * 1e8) / 1e8;
let text = read.text;
const totals = new Map<string, { shapes: number; dropped: number; bridges: number; area: number; before: number; points: number; was: number }>();
for (const job of jobs) {
  const result = results[job.id]!;
  const target = targets.get(job.id)!;
  const [was, now] = [JSON.stringify(target.d), JSON.stringify(result.rings.map((ring) => `M ${ring.map(([x, y]) => `${r8(x!)} ${r8(y!)}`).join(" L ")} Z`).join(" "))];
  const at = text.indexOf(was);
  if (at < 0 || text.indexOf(was, at + 1) >= 0) throw new Error(`${job.id}: its path data is not exactly once in the text`);
  text = text.slice(0, at) + now + text.slice(at + was.length);
  target.d = JSON.parse(now);
  const key = job.id.split("/").slice(0, 2).join(" ");
  const t = totals.get(key) ?? totals.set(key, { shapes: 0, dropped: 0, bridges: 0, area: 0, before: 0, points: 0, was: 0 }).get(key)!;
  t.shapes++; t.dropped += result.dropped; t.bridges += result.bridges; t.area += result.bridge_area; t.before += result.area_before;
  t.points += result.rings.reduce((n, ring) => n + ring.length, 0); t.was += job.rings.reduce((n, ring) => n + ring.length, 0);
}
for (const [key, t] of totals) console.log(`CLOSE ${asset.id} 1:${key}: ${t.shapes} outlines, ${t.dropped} squares dropped, ${t.bridges} gaps filled with ${(t.area * 1e6).toFixed(1)} mm² (${((100 * t.area) / t.before).toFixed(4)} % of the area), points ${t.was} -> ${t.points}`);
const NOTE = { en: "Leaves that meet edge to edge are drawn grown together: a gap narrower than 0.01 mm on paper between the outlines of one bone and light is closed along its length.", de: "Blätter, die Kante an Kante liegen, sind zusammengewachsen gezeichnet: ein Spalt unter 0,01 mm auf dem Papier zwischen den Umrissen eines Knochens und einer Belichtung ist auf seiner Länge geschlossen." } as const;
const scales = [...new Set(jobs.map((job) => job.id.split("/")[0]!))];
for (const language of ["en", "de"] as const) {
  const texts = new Set(scales.map((scale) => asset.representations[scale].decisions.merged[language] as string).filter((value) => !value.includes(NOTE[language])));
  for (const value of texts) {
    const sharing = scales.filter((scale) => asset.representations[scale].decisions.merged[language] === value);
    const was = JSON.stringify(value);
    if (text.split(was).length - 1 !== sharing.length) throw new Error(`the decision "merged" (${language}) of 1:${sharing.join(", 1:")} is not exactly ${sharing.length} times in the text`);
    text = text.replaceAll(was, () => JSON.stringify(`${value} ${NOTE[language]}`));
    for (const scale of sharing) asset.representations[scale].decisions.merged[language] = `${value} ${NOTE[language]}`;
  }
}
if (JSON.stringify(JSON.parse(text)) !== JSON.stringify(read.doc)) throw new Error("the rewritten text is not the changed document");
writeFileSync(values.out!, text);
console.log(`written ${values.out}, ${read.text.length} -> ${text.length} characters, every other byte kept`);
