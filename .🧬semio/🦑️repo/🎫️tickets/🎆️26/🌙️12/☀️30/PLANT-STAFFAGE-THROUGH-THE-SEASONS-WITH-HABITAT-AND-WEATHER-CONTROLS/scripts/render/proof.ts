/** 🧾️ Central proof of one plant: three contact sheets drawn tile by tile (one drawing in memory at a time) and the rule findings.
 *
 * proof.ts <asset> <out-folder> [sheet letters, default ABC] [no-check]
 * With the check: rule findings, detached organs and style findings (dropped foliage, stem, pens; every stage and style). R alone draws nothing.
 * S: authored, full, flowering and first stage in all five styles. A: every stage, 1:50, side elevation. B: resting, flowering or first, authored and last stage as axonometric and plan, one front, snow, drought, frost, two styles. C: four stages at 1:100, 1:200 and 1:500.
 */
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
const S = process.env.STAFFAGE ?? "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const load = (path: string): Promise<any> => import(join(S, path));
if (process.env.PROBE !== undefined) {
  await import(process.env.PROBE);
  process.exit(0);
}
const [id, out, letters = "ABC", noCheck] = process.argv.slice(2) as [string, string, string?, string?];
const { plantOf, seasonPath, calendarOf, seasonIssues, seasonValidator, detachmentIssues, greyIssues, swatchIssues, outlivedIssues, groundedIssues, penIssues } = await load("🔨️modules/🍂️season/🩺️check/🟦️.ts");
const { seasonedAsset, seasonedRendition } = await load("🔨️modules/🍂️season/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, defaultDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { svgMarkup } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");
const json = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const asset = plantOf(id);
const season = json(seasonPath(id)).season;
const habitat = json(join(S, "🗂️catalog/🌳️vegetation", id, "🌱️habitat/🔣️.json")).habitat;
const styled = (style: string): any => (style === "realistic" ? undefined : { entry: json(join(S, "🗂️catalog/🎭️styles", style, "🔣️.json")).style, rendition: json(join(S, "🗂️catalog/🌳️vegetation", id, "🎭️styles", style, "🔣️.json")).rendition });
mkdirSync(out, { recursive: true });
await loadAxonometric();
function newest(folder: string): number { return Math.max(0, ...readdirSync(folder, { withFileTypes: true }).map((entry) => (entry.isDirectory() ? (entry.name === "🩺️check" ? 0 : newest(join(folder, entry.name))) : /\.ts$/u.test(entry.name) ? statSync(join(folder, entry.name)).mtimeMs : 0))); }
const lines: string[] = [];
const tiles = join(out, "tiles", id);
mkdirSync(tiles, { recursive: true });
const engine = ["🔨️modules/🍂️season", "🔨️modules/🧮️evaluation", "🔨️modules/🎨️depiction"].map((folder) => newest(join(S, folder)));
function written(folder: string): number { return Math.max(0, ...readdirSync(folder, { withFileTypes: true }).map((entry) => (entry.isDirectory() ? (entry.name === "🌱️habitat" ? 0 : written(join(folder, entry.name))) : statSync(join(folder, entry.name)).mtimeMs))); }
const stamp = Math.max(written(join(seasonPath(id), "..", "..")), ...engine);
const rulesStamp = Math.max(stamp, newest(join(S, "🔨️modules/🍂️season/🩺️check")));
const fresh = (path: string): boolean => existsSync(path) && statSync(path).mtimeMs > (path.endsWith(".json") ? rulesStamp : stamp);
type Tile = { stage: string; at?: number; scale?: number; viewpoint?: string; style?: string; snow?: number; drought?: number; frost?: number };
const W = 760;
const escape = (text: string): string => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;");
async function tile(t: Tile, height: number): Promise<Buffer> {
  const { stage, at = 0.5, scale = 50, viewpoint = "elevation", style = "realistic", snow = 0, drought = 0, frost = 0 } = t;
  const label = [stage, at === 0.5 ? "" : `@${at}`, scale === 50 ? "" : `1:${scale}`, viewpoint === "elevation" ? "" : viewpoint, style === "realistic" ? "" : style, snow ? "snow" : "", drought ? "drought" : "", frost ? "frost" : ""].filter(Boolean).join(" ");
  const caption = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="34"><rect width="100%" height="100%" fill="#ffffff"/><text x="${W / 2}" y="24" font-size="20" font-family="Helvetica" text-anchor="middle" fill="#001117">${escape(label)}</text></svg>`);
  const kept = join(tiles, `${label.replace(/[ :@.]/gu, "_")}-${height}`);
  if (fresh(`${kept}.png`) && existsSync(`${kept}.txt`)) { lines.push(readFileSync(`${kept}.txt`, "utf8")); return readFileSync(`${kept}.png`); }
  let picture: Buffer;
  const from = performance.now();
  const tries = fresh(`${kept}.tries`) ? Number(readFileSync(`${kept}.tries`, "utf8")) : 0;
  writeFileSync(`${kept}.tries`, String(tries + 1));
  try {
    if (tries >= 3) throw new Error("given up: the process was stopped three times while drawing this tile (memory)");
    const state = { stage, progress: at, snow, drought, frost };
    const made = seasonedAsset(asset, season, state);
    const dress = styled(style);
    const styling = dress === undefined ? undefined : { style: dress.entry, rendition: seasonedRendition(dress.rendition, asset, season, state) };
    const selector = { kind: "scale", scale: { denominator: scale } } as const;
    const evaluated = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector, styling);
    const scene = depict(evaluated, { ...defaultDepictionOptions(style, "light-solid", "en", scale, viewpoint), representation: selector, profile: { id: "proof", title: { en: "Proof", de: "Probe" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 }, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: true } });
    const { xMm, yMm } = scene.metadata.origin;
    let [x0, x1, y0, y1] = [xMm, xMm, yMm, yMm];
    for (const layer of scene.layers) if (layer.id !== "background" && layer.id !== "ground") for (const item of layer.items) if (item.kind === "path") for (const c of item.commands) if (c.op !== "Z") { x0 = Math.min(x0, c.x); x1 = Math.max(x1, c.x); y0 = Math.min(y0, c.y); y1 = Math.max(y1, c.y); }
    const pad = Math.max(x1 - x0, y1 - y0) * 0.03;
    const box = [x0 - pad, y0 - pad, x1 - x0 + 2 * pad, y1 - y0 + 2 * pad];
    const zoom = Math.min(W / box[2]!, height / box[3]!);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="${box[2]! * zoom}" height="${box[3]! * zoom}" viewBox="${box.join(" ")}">${svgMarkup(scene)}</svg>`;
    picture = await sharp(Buffer.from(svg), { limitInputPixels: false, unlimited: true } as object).resize({ width: W, height, fit: "contain", background: "#f7f3e3" }).png().toBuffer();
    lines.push(`${label}: ${Math.round(performance.now() - from)} ms, height ${((yMm - y0) * scale / 1000).toFixed(2)} m, width ${((x1 - x0) * scale / 1000).toFixed(2)} m`);
  } catch (error) {
    lines.push(`REFUSED ${label}: ${(error as Error).message.slice(0, 300)}`);
    picture = await sharp({ create: { width: W, height, channels: 3, background: "#ffd9d9" } }).png().toBuffer();
  }
  (globalThis as any).Bun?.gc(true);
  const done = await sharp({ create: { width: W, height: height + 34, channels: 3, background: "#ffffff" } }).composite([{ input: picture, left: 0, top: 0 }, { input: caption, left: 0, top: height }]).png().toBuffer();
  writeFileSync(`${kept}.txt`, lines.at(-1)!);
  writeFileSync(`${kept}.png`, done);
  if (process.memoryUsage().rss > 900 * 2 ** 20) process.exit(10);
  return done;
}
async function sheet(letter: string, tiles: readonly Tile[], height: number, columns: number): Promise<void> {
  const layers = [];
  for (const [i, t] of tiles.entries()) layers.push({ input: await tile(t, height), left: (i % columns) * (W + 8), top: Math.floor(i / columns) * (height + 42) });
  await sharp({ create: { width: columns * (W + 8), height: Math.ceil(tiles.length / columns) * (height + 42), channels: 3, background: "#ffffff" } }).composite(layers).png({ palette: true }).toFile(join(out, `${id}-${letter}.png`));
}
const { heightM, widthM } = asset.dimensions;
const tall = Math.round(Math.min(1100, Math.max(420, (W * heightM) / widthM)));
const stages: string[] = season.stages.map((s: any) => s.stage);
const named = (pattern: RegExp): string | undefined => stages.find((s) => pattern.test(s));
const four = [...new Set([stages[0]!, named(/flower|bloom|blossom/u) ?? stages[1]!, habitat.authored as string, named(/colour|ripe|autumn/u) ?? stages.at(-1)!])];
if (letters.includes("A")) await sheet("A", stages.map((stage) => ({ stage })), tall, Math.min(4, stages.length));
if (letters.includes("B")) await sheet("B", [...four.map((stage) => ({ stage, viewpoint: "axonometric" })), ...four.map((stage) => ({ stage, viewpoint: "plan" })), { stage: four[0]!, viewpoint: "front" }, ...(season.weather.snow ? [{ stage: stages[0]!, snow: 1 }] : []), ...(season.weather.drought ? [{ stage: habitat.authored as string, drought: 1 }] : []), ...(season.weather.frost ? [{ stage: four[1]!, frost: 1 }] : []), { stage: four[1]!, style: "aquarell" }, { stage: four[3] ?? four[0]!, style: "manga" }], Math.min(tall, 760), 4);
if (letters.includes("S")) await sheet("S", [...new Set([habitat.authored as string, named(/full|summer/u) ?? four[3] ?? four[1]!, four[1]!, four[0]!])].slice(0, 4).flatMap((stage) => ["aquarell", "futuristic", "goofy", "manga", "retro"].map((style) => ({ stage, style }))), tall, 5);
if (letters.includes("C")) await sheet("C", [100, 200, 500].flatMap((scale) => four.map((stage) => ({ stage, scale }))), Math.min(tall, 640), four.length);
if (noCheck === undefined) {
  const rules = join(tiles, "rules.json");
  if (!fresh(rules)) {
    writeFileSync(rules, JSON.stringify([...seasonValidator()({ $schema: "", version: "semio.staffage-season/v1", season }), ...seasonIssues(asset, season, calendarOf(id)), ...swatchIssues(asset, season), ...greyIssues(asset, season, [50])]));
    if (process.memoryUsage().rss > 700 * 2 ** 20) process.exit(10);
  }
  const issues = json(rules) as string[];
  lines.push(`rule findings: ${issues.length}`, ...issues.slice(0, 25));
  const loose: string[] = stages.flatMap((stage) => {
    const kept = join(tiles, `loose-${stage}.json`);
    if (fresh(kept)) return json(kept) as string[];
    const found: string[] = detachmentIssues(asset, season, [50], [stage]);
    writeFileSync(kept, JSON.stringify(found));
    (globalThis as any).Bun?.gc(true);
    if (process.memoryUsage().rss > 700 * 2 ** 20) process.exit(10);
    return found;
  });
  lines.push(`detached at 1:50: ${loose.length}`, ...loose.slice(0, 25));
  const judged = (name: string, make: () => string[]): string[] => {
    const kept = join(tiles, `style-${name}.json`);
    if (fresh(kept)) return json(kept) as string[];
    const found = make();
    writeFileSync(kept, JSON.stringify(found));
    (globalThis as any).Bun?.gc(true);
    if (process.memoryUsage().rss > 700 * 2 ** 20) process.exit(10);
    return found;
  };
  const styles = [...judged("pens", () => penIssues(asset)), ...stages.flatMap((stage) => [...[500, 200, 100, 50].flatMap((scale) => judged(`foliage-${stage}-${scale}`, () => outlivedIssues(asset, season, [stage], [scale]))), ...judged(`stem-${stage}`, () => groundedIssues(asset, season, [stage]))])];
  lines.push(`style findings: ${styles.length}`, ...styles.slice(0, 40));
}
writeFileSync(join(out, `${id}.txt`), `${lines.join("\n")}\n`);
console.log(id, "done", Math.round(performance.now() / 1000), "s", Math.round(process.memoryUsage().rss / 2 ** 20), "MB", lines.filter((l) => /^(REFUSED|rule|detached|style f)/u.test(l)).join(" | ").slice(0, 300));
