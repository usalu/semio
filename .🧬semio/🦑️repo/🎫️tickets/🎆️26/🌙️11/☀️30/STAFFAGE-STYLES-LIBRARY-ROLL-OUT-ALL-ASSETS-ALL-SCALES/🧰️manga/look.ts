/** 🔭️ Check and preview of one manga rendition at the scales asked for: the style schema (ajv), `validateRendition` (bones, swatches, kernel volume validators, 2D and 3D envelope), the envelope and silhouette numbers,
 * and one contact sheet per scale drawn by the real engine (2D elevation, front, plan and the styled axonometric body from two cameras), every scale magnified to the same size on screen, plus a strip at true paper size.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> look.ts --asset <category>/<slug> [--scales 100,200,500] [--rendition <draft file>] [--pose <id> | --clip <id> --t <s>] [--view light-solid] [--png none]`
 * Writes `T2/🗑️generated/manga/look/<slug>-<scale>[-<pose|clip>].png`. Until the manga registry has pens for a scale, the pens proposed in `🎚️manga-scale-rules.md` are used in memory.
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
const boxOf = (state: any, viewpoint: string): Box => {
  const points = state.shapes[viewpoint].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
  return { x0: Math.min(...points.map((p: any) => p.x)), x1: Math.max(...points.map((p: any) => p.x)), y0: Math.min(...points.map((p: any) => p.y)), y1: Math.max(...points.map((p: any) => p.y)) };
};
const pct = (n: number): string => `${(n * 100).toFixed(1)} %`;
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const tag = flags.has("clip") ? `-${flags.get("clip")}` : flags.has("pose") ? `-${flags.get("pose")}` : "";
const out = join(HERE, "../🗑️generated/manga/look");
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
  const e = boxOf(rest, "elevation"), f = boxOf(rest, "front"), p = boxOf(rest, "plan");
  const names = WORLD_AXES as readonly string[];
  const ahead = names.findIndex((n) => /ahead|x/iu.test(n)), up = names.findIndex((n) => /up|y/iu.test(n)), left = names.findIndex((n) => /left|z/iu.test(n));
  const span = (a: number): [number, number] => [body.min[a], body.max[a]];
  const edge = (lo: number, hi: number, s: [number, number]): number => Math.max(Math.abs(s[0] - lo), Math.abs(s[1] - hi)) / (hi - lo);
  const vertical: [number, number] = [body.min[up] + lift, body.max[up] + lift];
  const sil = { elevation: Math.max(edge(e.x0, e.x1, span(ahead)), edge(e.y0, e.y1, vertical)), front: Math.max(edge(f.x0, f.x1, span(left)), edge(f.y0, f.y1, vertical)), plan: Math.max(edge(p.x0, p.x1, span(ahead)), edge(p.y0, p.y1, span(left))) };
  console.log(`1:${scale}: shapes ${VIEWS.map((v) => representation.geometry[v].length).join("/")}, solids ${volume.body.length} | 2D envelope ${flat} | 3D envelope ${solid} | silhouette 3D vs 2D at rest: elevation ${pct(sil.elevation)}, front ${pct(sil.front)}, plan ${pct(sil.plan)} | axes ${names.join(",")} body ${body.min.map((n: number) => n.toFixed(3))}..${body.max.map((n: number) => n.toFixed(3))} real ${reference.min.map((n: number) => n.toFixed(3))}..${reference.max.map((n: number) => n.toFixed(3))}`);
  if (flags.get("png") === "none") continue;
  const state = evaluate(asset, query, selector, styling);
  const cells: { name: string; svg: string; w: number; h: number }[] = [];
  for (const viewpoint of VIEWS) {
    const scene = depict(state, { ...textlessDepictionOptions("manga", view, denominator, viewpoint), marginMm: 1.5 });
    cells.push({ name: viewpoint, svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm });
  }
  for (const [name, azimuthDeg, elevationDeg] of [["axo front-left", -35, 20], ["axo back-right", 145, 25]] as const) {
    try {
      const scene = depict(state, { ...textlessDepictionOptions("manga", view, denominator, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg }, marginMm: 1.5 }, {});
      cells.push({ name, svg: writeSvg(scene), w: scene.widthMm, h: scene.heightMm });
    } catch (error) {
      console.log(`   ${name}: ${(error as Error).message.slice(0, 300)}`);
    }
  }
  const high = Number(flags.get("height") ?? 260);
  const zoom = (c: { w: number; h: number }): number => Math.min(high / c.h, 330 / c.w);
  const paper = 4;
  const sized = (c: { svg: string; w: number; h: number }, f: number): string => c.svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="${(c.w * f).toFixed(0)}" height="${(c.h * f).toFixed(0)}"`);
  const big = cells.map((c) => `<div style="display:inline-block;margin:4px;vertical-align:bottom"><div style="font:11px sans-serif;color:#888">${c.name}</div>${sized(c, zoom(c))}</div>`).join("");
  const truth = cells.slice(0, 3).map((c) => `<span style="margin:6px;vertical-align:bottom;display:inline-block">${sized(c, paper)}</span>`).join("");
  const width = Math.ceil(cells.reduce((n, c) => n + c.w * zoom(c) + 12, 24));
  const height = Math.ceil(high + Math.max(...cells.map((c) => c.h)) * paper + 90);
  const html = `<html><body style="margin:8px;background:${view.startsWith("dark") ? "#0e0e0e" : "#fff"}"><div style="font:bold 13px sans-serif;color:#888">${slug} manga 1:${scale}${tag} (magnified) </div><div style="white-space:nowrap">${big}</div><div style="font:11px sans-serif;color:#888">paper size at 4 px/mm</div><div style="white-space:nowrap">${truth}</div></body></html>`;
  const png = join(out, `${slug}-${scale}${tag}${view === "light-solid" ? "" : `-${view}`}.png`);
  const file = png.replace(/\.png$/u, ".html");
  writeFileSync(file, html);
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = spawnSync(chrome!, ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", `--screenshot=${png}`, `--window-size=${Math.min(width, 3800)},${Math.min(height, 2400)}`, `file://${file}`], { stdio: "ignore" });
    if (r.status === 0 && existsSync(png)) break;
  }
  console.log(`   ${png}`);
}
