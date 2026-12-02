/** 🧊 Evaluate posed meshes and envelopes where a styled volume has no drawing. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(dirname(fileURLToPath(import.meta.url)));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));

const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { volumeIssues } = await load("🔨️modules/🗂️catalog/🧊️volume/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { BANDS, shaded } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🟦️.ts");
const { toneColour } = await load("🔨️modules/🎨️depiction/🖍️palette/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");
const { writeSvg } = await load("🔨️modules/📤️export/🖼️svg/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset");
const styleId = flags.get("style") ?? "futuristic";
const SCALE = Number(flags.get("scale") ?? 50);
const KEY = String(SCALE);
if (slug === undefined || styleId === undefined) {
  console.error("usage: styled-model-preview.ts --asset <slug> --style <style> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <dir>]\nAufruf: styled-model-preview.ts --asset <Slug> --style <Stil> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8] [--out <Ordner>]");
  process.exit(2);
}
const pxPerMm = Number(flags.get("px-per-mm") ?? (8 * SCALE) / 50);
const out = join(HERE, "🗑️generated", styleId);
mkdirSync(out, { recursive: true });

const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
const style = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === styleId);
if (style === undefined || style.rendition !== "file") throw new Error(`"${styleId}" is no file style / "${styleId}" ist kein Dateistil`);
const document = flags.has("rendition") ? JSON.parse(readFileSync(resolve(flags.get("rendition")!), "utf8")) : await readRendition(loaded.categoryFolder, loaded.folder, styleId, root);
if (document === null) throw new Error(`no rendition file of "${slug}" in "${styleId}" / keine Wiedergabedatei von "${slug}" in "${styleId}"`);
const rendition = document.rendition;
const volume = (rendition as any).volumes?.[KEY];
if (volume === undefined) throw new Error(`rendition has no volumes["50"] yet / die Wiedergabe hat noch kein volumes["50"]`);

const asset = loaded.asset;
const swatchOfSolid = new Map<string, string>(volume.body.map((s: any) => [s.id, s.swatch]));
const colourOf = (swatch: string): string => {
  const entry = style.swatches[swatch];
  if (entry === undefined) throw new Error(`unknown swatch "${swatch}" of "${styleId}" / unbekannte Farbfläche "${swatch}"`);
  return entry.light;
};
const clone = structuredClone(asset);
clone.volumes[KEY] = { ...clone.volumes[KEY], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };

const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const styling = { style, rendition };
const stateOf = (a: any, q: any, s?: any): any => evaluate(a, q, selector, s);
const restOf = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-preview", bones: {}, ground: undefined, contacts: undefined }); return stateOf(c, { kind: "pose", pose: "rest-preview" }); };

console.log(`== ${slug} / ${styleId} / ${query.kind === "pose" ? query.pose : `${query.clip}@${query.timeS}s`} ==`);
const issues = (volumeIssues(clone) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter((i) => !(i.code === "volume-empty" && /\.(thermal|structure)$/u.test(i.path)));
console.log(issues.length === 0 ? "volume validators: ok" : `volume validators: ${issues.length} issue(s)`);
for (const issue of issues) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en}`);
for (const solid of volume.body) if (style.swatches[solid.swatch] === undefined) console.log(`  style-swatch-unknown ${solid.id}: ${solid.swatch}`);
const verdict = (validateRendition(asset, style, rendition) as readonly { path: string; code: string; message: { en: string; de: string } }[]).filter(() => true);
console.log(verdict.length === 0 ? "validateRendition: ok" : `validateRendition: ${verdict.length} issue(s)`);
for (const issue of verdict.slice(0, 14)) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);

type Soup = { vertices: Float64Array; indices: Uint32Array; part: Uint32Array; parts: { id: string; kind: string; role: string }[] };
function soupOf(a: any, state: any): Soup {
  const slots = new Slots();
  const mm = SCALE / 1000;
  const surfaces = surfacesAt(a, SCALE, "body");
  const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(a.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfaces) } }, slots }, state, {});
  return poseSoup(a, frame, slots.map, SCALE, "body");
}
type Box = [number, number, number, number, number, number];
const world = (s: Soup, i: number): [number, number, number] => [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
function boxOf(s: Soup): Box {
  const b: Box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (let t = 0; t < s.part.length; t++) {
    const p = s.parts[s.part[t]!]!;
    if (p.kind !== "solid" || p.role === "ground") continue;
    for (let c = 0; c < 3; c++) {
      const v = world(s, s.indices[3 * t + c]!);
      for (let a = 0; a < 3; a++) { b[a] = Math.min(b[a]!, v[a]!); b[a + 3] = Math.max(b[a + 3]!, v[a]!); }
    }
  }
  return b;
}
function envelope(label: string, styled: Box, real: Box): void {
  const names = ["x (ahead)", "y (up)", "z (left)"];
  const parts = names.map((n, a) => {
    const rl = real[a + 3]! - real[a]!;
    const d = Math.max(Math.abs(styled[a]! - real[a]!), Math.abs(styled[a + 3]! - real[a + 3]!)) / rl;
    return `${n} ${styled[a]!.toFixed(3)}..${styled[a + 3]!.toFixed(3)} (real ${real[a]!.toFixed(3)}..${real[a + 3]!.toFixed(3)}) dev ${(d * 100).toFixed(1)} %${d > style.envelope.tolerance ? " ENVELOPE!" : ""}`;
  });
  console.log(`3D envelope ${label}: ${parts.join(" | ")}`);
}

const posed = soupOf(clone,stateOf(clone,query));
envelope("pose",boxOf(posed),boxOf(soupOf(asset,stateOf(asset,query))));
envelope("rest",boxOf(soupOf(clone,restOf(clone))),boxOf(soupOf(asset,restOf(asset))));
const triangles=[];
for(let t=0;t<posed.part.length;t++){
 const solid=posed.parts[posed.part[t]!]!;
 if(solid.kind!=="solid" || solid.role==="ground")continue;
 const points=[0,1,2].map(c=>world(posed,posed.indices[t*3+c]!));
 triangles.push([colourOf(swatchOfSolid.get(solid.id)!),points]);
}
const target=join(out,`${slug}-${SCALE}-volume-${query.kind}.json`);
writeFileSync(target,JSON.stringify(triangles));
console.log(target);
