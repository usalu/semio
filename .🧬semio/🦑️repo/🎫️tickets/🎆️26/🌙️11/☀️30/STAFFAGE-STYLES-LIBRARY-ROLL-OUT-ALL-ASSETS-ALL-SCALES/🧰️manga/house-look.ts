/** 🔭️ Check and preview of one manga house rendition (lane fable-houses-manga; `look.ts` with one sheet of the three drawings and one of three axonometrics, each cell `--width` px wide, `--cells` filters by name) at the scales asked for: the style schema (ajv), `validateRendition` (bones, swatches, kernel volume validators, 2D and 3D envelope), the envelope and silhouette numbers,
 * and one contact sheet per scale drawn by the real engine (2D elevation, front, plan and the styled axonometric body from two cameras), every scale magnified to the same size on screen, plus a strip at true paper size.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> look.ts --asset <category>/<slug> [--scales 100,200,500] [--rendition <draft file>] [--pose <id> | --clip <id> --t <s>] [--view light-solid] [--png none]`
 * Writes `T2/🗑️generated/manga/houses/<slug>-<scale>[-<pose|clip>]-{2d,3d}.png`. Until the manga registry has pens for a scale, the pens proposed in `🎚️manga-scale-rules.md` are used in memory.
 * @see ./author.py
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "../../../../../../../..");
const S = join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { validateRendition, boxDeviation } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { solveRig } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const { restBounds, boundsDeviation, WORLD_AXES } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const path = flags.get("asset")!;
const slug = path.split("/")[1]!;
const read = (file: string): any => JSON.parse(readFileSync(file, "utf8"));
const asset = read(join(S, "🗂️catalog", path, "🔣️.json")).asset;
const style = read(join(S, "🗂️catalog/🎭️styles/manga/🔣️.json")).style;
const PROPOSED: Record<string, unknown> = { "100": { body: 0.18, detail: 0.08, texture: 0.04, glazing: 0.08, ground: 0.18 }, "200": { body: 0.15, detail: 0.07, texture: 0.04, glazing: 0.07, ground: 0.15 }, "500": { body: 0.12, detail: 0.06, texture: 0.04, glazing: 0.06, ground: 0.12 } };
style.pens = { ...PROPOSED, ...style.pens };
const document = read(flags.get("rendition") ? resolve(flags.get("rendition")!) : join(S, "🗂️catalog", path, "🎭️styles/manga/🔣️.json"));
const rendition = document.rendition;
const scales = (flags.get("scales") ?? Object.keys(rendition.representations).join(",")).split(",").filter((s) => rendition.representations[s] !== undefined);
const view = flags.get("view") ?? "light-solid";

const schema = (file: string): unknown => JSON.parse(readFileSync(join(S, file), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"$id": "semio.staffage-style/v1"', '"$id": "https://semio.tech/semio.staffage-style/v1"'));
const Ajv = createRequire(join(ROOT, "package.json"))("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
const schemaOk = check(document) as boolean;
const issues = validateRendition(asset, style, rendition) as { path: string; code: string; message: { en: string } }[];
console.log(`== ${slug}: schema ${schemaOk ? "ok" : JSON.stringify(check.errors?.slice(0, 5))}; issues ${issues.length}`);
for (const issue of issues.slice(0, 20)) console.log(`   ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 220)}`);

const VIEWS = ["elevation", "front", "plan"] as const;
type Box = { x0: number; x1: number; y0: number; y1: number };
const boxOf = (state: any, viewpoint: string, skip: ReadonlySet<string> = new Set()): Box => {
  const points = state.shapes[viewpoint].filter((s: any) => s.shape.role !== "ground" && !skip.has(s.shape.id) && !(skip.size > 0 && s.shape.id.startsWith("terrain-"))).flatMap((s: any) => s.rings.flat());
  return { x0: Math.min(...points.map((p: any) => p.x)), x1: Math.max(...points.map((p: any) => p.x)), y0: Math.min(...points.map((p: any) => p.y)), y1: Math.max(...points.map((p: any) => p.y)) };
};
const pct = (n: number): string => `${(n * 100).toFixed(1)} %`;
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const tag = flags.has("clip") ? `-${flags.get("clip")}` : flags.has("pose") ? `-${flags.get("pose")}` : "";
const out = join(HERE, "../🗑️generated/manga/houses");
mkdirSync(out, { recursive: true });
await loadAxonometric();
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"].find((c) => c !== undefined && c !== "" && existsSync(c));
const styling = { style, rendition };
const zero = { ...asset, poses: [...asset.poses, { ...asset.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [] }] };

for (const scale of scales) {
  const denominator = Number(scale);
  const selector = { kind: "scale", scale: { denominator } };
  const representation = rendition.representations[scale];
  const volume = rendition.volumes[scale];
  const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...asset.representations[scale], geometry: representation.geometry } } };
  const real = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const styled = evaluate(derived, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
  const flat = VIEWS.map((v) => `${v} ${pct(boxDeviation(boxOf(styled, v), boxOf(real, v)))}`).join(", ");
  const body = restBounds(asset, volume.body, denominator);
  const reference = restBounds(asset, asset.volumes[scale].body, denominator);
  const solid = (boundsDeviation(body, reference) as number[]).map((d, a) => `${WORLD_AXES[a]} ${pct(d)}`).join(", ");
  const rest = evaluate({ ...zero, representations: derived.representations }, { kind: "pose", pose: "zero-rest" }, selector);
  const placement = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 })[asset.rig.root];
  const lift = rest.bones[asset.rig.root].origin.y - placement[5];
  const grounded = new Set<string>(volume.body.filter((s: any) => s.role === "ground").map((s: any) => s.id));
  const e = boxOf(rest, "elevation", grounded), f = boxOf(rest, "front", grounded), p = boxOf(rest, "plan", grounded);
  const names = WORLD_AXES as readonly string[];
  const ahead = names.findIndex((n) => /ahead|x/iu.test(n)), up = names.findIndex((n) => /up|y/iu.test(n)), left = names.findIndex((n) => /left|z/iu.test(n));
  const record = join(HERE, "../🗑️generated/manga/house-hidden", `${slug}.json`);
  const hidden: Record<string, string[]> = existsSync(record) ? read(record)[scale] ?? {} : {};
  const seen = (v: string): any => (hidden[v]?.length ? restBounds(asset, volume.body.filter((s: any) => !hidden[v]!.includes(s.id)), denominator) : body);
  const span = (a: number, v: string): [number, number] => [seen(v).min[a], seen(v).max[a]];
  const rise = (v: string): [number, number] => [seen(v).min[up] + lift, seen(v).max[up] + lift];
  const edge = (lo: number, hi: number, s: [number, number]): number => Math.max(Math.abs(s[0] - lo), Math.abs(s[1] - hi)) / (hi - lo);
  if (flags.has("boxes")) for (const v of VIEWS) console.log(`   far 1:${scale} ${v}: ${rest.shapes[v].filter((x: any) => x.shape.role !== "ground" && !grounded.has(x.shape.id) && !x.shape.id.startsWith("terrain-")).map((x: any) => [Math.min(...x.rings.flat().map((q: any) => q.x)), x.shape.id] as [number, string]).sort((a: [number, string], b: [number, string]) => a[0] - b[0]).slice(0, 3).map((x: [number, string]) => `${x[1]} ${x[0].toFixed(2)}`).join(", ")}`);
  if (flags.has("boxes")) console.log(`   boxes 1:${scale}: ${VIEWS.map((v, i) => `${v} drawn ${[e, f, p][i]!.x0.toFixed(2)}..${[e, f, p][i]!.x1.toFixed(2)} × ${[e, f, p][i]!.y0.toFixed(2)}..${[e, f, p][i]!.y1.toFixed(2)} body ${seen(v).min.map((n: number) => n.toFixed(2))}..${seen(v).max.map((n: number) => n.toFixed(2))} lift ${lift.toFixed(2)}`).join(" | ")}`);
  const sil = { elevation: Math.max(edge(e.x0, e.x1, span(ahead, "elevation")), edge(e.y0, e.y1, rise("elevation"))), front: Math.max(edge(f.x0, f.x1, span(left, "front")), edge(f.y0, f.y1, rise("front"))), plan: Math.max(edge(p.x0, p.x1, span(ahead, "plan")), edge(p.y0, p.y1, span(left, "plan"))) };
  console.log(`1:${scale}: shapes ${VIEWS.map((v) => representation.geometry[v].length).join("/")}, solids ${volume.body.length} | 2D envelope ${flat} | 3D envelope ${solid} | silhouette 3D body vs 2D without the ground solids (terrain, water, lawn shadows excluded on both sides; solids whose outline another part hides in a view left out of that view: ${VIEWS.map((v) => hidden[v]?.length ?? 0).join("/")}) at rest: elevation ${pct(sil.elevation)}, front ${pct(sil.front)}, plan ${pct(sil.plan)} | axes ${names.join(",")} body ${body.min.map((n: number) => n.toFixed(3))}..${body.max.map((n: number) => n.toFixed(3))} real ${reference.min.map((n: number) => n.toFixed(3))}..${reference.max.map((n: number) => n.toFixed(3))}`);
  if (flags.get("png") === "none") continue;
  const state = evaluate(asset, query, selector, styling);
  const fill = style.paint.fill;
  const budget = Number(flags.get("dots") ?? 600000);
  const toned = (id: string | undefined): boolean => (id ?? "").startsWith("tone");
  const dotsOf = (viewpoint: string): number => fill.kind !== "tone" ? 0 : state.shapes[viewpoint].filter((q: any) => q.shape.role !== "glazing" && toned(q.shape.swatch)).reduce((n: number, q: any) => { const ps = q.rings.flat(); const xs = ps.map((v: any) => v.x), ys = ps.map((v: any) => v.y); return n + ((Math.max(...xs) - Math.min(...xs)) * (Math.max(...ys) - Math.min(...ys)) * (1000 / denominator) ** 2) / fill.spacingMm ** 2; }, 0);
  const cells: { name: string; svg: string; w: number; h: number }[] = [];
  const only = flags.get("cells")?.split(",");
  const wanted = (name: string): boolean => only === undefined || only.some((o) => name === o || name === `axo ${o}`);
  const peak = (name: string): void => console.log(`   memory after ${name}: rss ${(process.memoryUsage().rss / 1048576).toFixed(0)} MB`);
  for (const viewpoint of VIEWS) {
    if (!wanted(viewpoint)) continue;
    const dots = dotsOf(viewpoint);
    if (dots > budget) { console.log(`   ${viewpoint}: NOT DRAWN, its screentone areas ask for about ${(dots / 1000).toFixed(0)}k dots (budget ${budget / 1000}k, --dots <n> raises it): every dot is a path command, 4 million of them took a bun process to 10 GB`); continue; }
    const scene = depict(state, { ...textlessDepictionOptions("manga", view, denominator, viewpoint), marginMm: 1.5 });
    cells.push({ name: viewpoint, svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm });
    peak(`${viewpoint} (svg ${(cells.at(-1)!.svg.length / 1048576).toFixed(1)} MB)`);
  }
  for (const [name, azimuthDeg, elevationDeg] of [["axo front-left", -35, 20], ["axo back-right", 145, 25], ["axo front-right", 35, 30]] as const) {
    if (!wanted(name)) continue;
    try {
      const scene = depict(state, { ...textlessDepictionOptions("manga", view, denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 1.5 }, {});
      cells.push({ name, svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm });
      peak(`${name} (svg ${(cells.at(-1)!.svg.length / 1048576).toFixed(1)} MB)`);
    } catch (error) {
      console.log(`   ${name}: ${(error as Error).message.slice(0, 300)}`);
    }
  }
  const wide = Number(flags.get("width") ?? 900);
  const sized = (c: { svg: string; w: number; h: number }): string => c.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${wide}" height="${((c.h * wide) / c.w).toFixed(0)}"`);
  let png = "";
  for (const [part, group] of [["2d", cells.filter((c) => !c.name.startsWith("axo"))], ["3d", cells.filter((c) => c.name.startsWith("axo"))]] as const) {
    const shown = group;
    if (shown.length === 0) continue;
    const html = `<html><body style="margin:8px;background:${view.startsWith("dark") ? "#0e0e0e" : "#fff"}">${shown.map((c) => `<div style="font:11px sans-serif;color:#888">${slug} manga 1:${scale}${tag} ${c.name}</div>${sized(c)}`).join("")}</body></html>`;
    const height = Math.ceil(shown.reduce((n, c) => n + (c.h * wide) / c.w + 22, 24));
    png = join(out, `${slug}-${scale}${tag}-${part}${only === undefined ? "" : `-${shown.map((c) => c.name.replace(/^axo /u, "")).join("+")}`}.png`);
    const file = png.replace(/\.png$/u, ".html");
    writeFileSync(file, html);
    for (let attempt = 0; attempt < 4; attempt++) {
      const r = spawnSync(chrome!, ["--headless=new", "--disable-gpu", "--in-process-gpu", "--disable-extensions", "--no-first-run", "--renderer-process-limit=1", "--hide-scrollbars", "--force-device-scale-factor=1", `--screenshot=${png}`, `--window-size=${wide + 16},${Math.min(height, 4000)}`, `file://${file}`], { stdio: "ignore" });
      if (r.status === 0 && existsSync(png)) break;
    }
    console.log(`   ${png}`);
  }
}
