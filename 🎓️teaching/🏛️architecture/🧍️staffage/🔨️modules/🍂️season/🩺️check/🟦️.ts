/** 🩺️ Season check CLI: validates a season file against the schema, against its plant, habitat calendar and style registry, and runs every stage through the pipeline.
 *
 * `repo tools exec bun -- <this file> --asset <id> [--season <json>] [--stage <id>[,<id>]] [--scale 50[,100]] [--snow 1] [--drought 1] [--frost 1] [--static] [--attach] [--quiet]`
 *
 * Without `--static` the rules also draw every rendition style once ({@link styleIssues}) and judge it in every stage ({@link outlivedIssues}, {@link groundedIssues}, {@link penIssues}). The file rules end with the attachment rule on the seasoned body of every eighth of every stage: a part organ reaches the authored body or the ground itself or through parts shown at that moment. `--static` stops after them (`--attach` says nothing more). Without `--static` every stage at every scale is transformed, evaluated, depicted in the three planar views and the axonometric view, solved thermally and structurally and built as a 3D model; the times are printed per stage. Exit code 1 when a rule or a stage fails.
 *
 * @see ../🟦️.ts — the transform
 * @see ../../../🧬️schema/🍂️season/🔣️.json — the contract
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import Ajv from "ajv";
import { PLANAR_VIEWPOINTS, SCALE_DENOMINATORS, VIEWPOINTS, type Asset, type ScaleDenominator, type VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { Season, SeasonDocument } from "../../../🧬️schema/🍂️season/🟦️.ts";
import type { HabitatDocument } from "../../../🧬️schema/🌱️habitat/🟦️.ts";
import { RENDITION_STYLE_IDS, type RenditionDocument, type StyleDocument } from "../../../🧬️schema/🎭️style/🟦️.ts";
import { PRINT_PROFILES, DEFAULT_PRINT_PROFILE } from "../../🖨️representation/🟦️.ts";
import { evaluate } from "../../🧮️evaluation/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🎨️depiction/🟦️.ts";
import { solveThermalAt } from "../../🌡️thermal/🟦️.ts";
import { solveStructure } from "../../🏗️structure/🟦️.ts";
import { modelOf } from "../../🧊️volume/🟦️.ts";
import { measureOf } from "../🧊️solids/🟦️.ts";
import { qualityOf } from "../../🧊️volume/⏱️job/🟦️.ts";
import { holdsSolid } from "../🧫️tissue/🟦️.ts";
import { THINNEST_PEN_MM, outliving, stemGaps, thinPens } from "./🎭️rendition/🟦️.ts";
import { WEATHER_KINDS } from "../🎚️state/🟦️.ts";
import { attachedAt, floatingIn, seasonedAsset, seasonedRendition, type SeasonState } from "../🟦️.ts";
import { bearersOf } from "../✏️drawing/🟦️.ts";
import { detached } from "../🧲️attachment/🟦️.ts";
import { LEAFY_KINDS, Palette, SEASON_STEPS, appearancesOf, heirsOf } from "../🎚️state/🟦️.ts";
import { membersOf, seasonBody } from "../🧱️body/🟦️.ts";

/** 📁️ The staffage folder. */
export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const VEGETATION = join(ROOT, "🗂️catalog/🌳️vegetation");
/** ⚖️ The largest size of a season file in bytes. */
export const SEASON_BYTES = 3 * 1024 * 1024;

const read = <T>(path: string): T => JSON.parse(readFileSync(path, "utf8")) as T;

/** 🌿️ The plant of the catalog. */
export const plantOf = (id: string): Asset => read<{ asset: Asset }>(join(VEGETATION, id, "🔣️.json")).asset;

/** 🗃️ The season file of a plant in the catalog. */
export const seasonPath = (id: string): string => join(VEGETATION, id, "🍂️season/🔣️.json");

/** 🗓️ The stages of the habitat calendar of a plant, `undefined` when it has no habitat file. */
export function calendarOf(id: string): HabitatDocument["habitat"]["calendar"] | undefined {
  const path = join(VEGETATION, id, "🌱️habitat/🔣️.json");
  return existsSync(path) ? read<HabitatDocument>(path).habitat.calendar : undefined;
}

/** 🗓️ Words that name a season or a state of one, in either language. */
export const SEASON_WORDS: Readonly<Record<"en" | "de", RegExp>> = {
  en: /\b(spring|summer|autumn|winter|flower(s|ing)?|bloom(ing)?|blossom|fruit(s|ing)?|ripe(ning)?|harvest|tasseling|snow\w*|leafless|January|February|March|April|June|July|August|September|October|November|December)\b|\bin May\b/i,
  de: /(frühling|frühjahr|sommer|herbst|winter|blüh|blüte|frucht|früchte|schnee|unbelaubt|januar|februar|april|juni|juli|september|oktober|november|dezember)|(?<!\p{L})(reif|ernte|(mai|märz|august)(?!\p{L}))/iu,
};
const names = (text: { readonly en: string; readonly de: string }): boolean => SEASON_WORDS.en.test(text.en) || SEASON_WORDS.de.test(text.de);

/** ✅️ The schema validator of season documents. */
export function seasonValidator(): (document: unknown) => string[] {
  const ajv = new Ajv({ allErrors: true, strict: false });
  ajv.addSchema(read(join(ROOT, "🧬️schema/🔣️.json")));
  ajv.addSchema(read(join(ROOT, "🧬️schema/🎭️style/🔣️.json")));
  const validate = ajv.compile(read(join(ROOT, "🧬️schema/🍂️season/🔣️.json")));
  return (document) => (validate(document) ? [] : (validate.errors ?? []).slice(0, 20).map((error) => `schema ${error.instancePath || "/"} ${error.message}${error.params && "additionalProperty" in error.params ? ` (${(error.params as { additionalProperty: string }).additionalProperty})` : ""}`));
}

const finite = (value: unknown): boolean => (typeof value === "number" ? Number.isFinite(value) : typeof value !== "object" || value === null || Object.values(value).every(finite));

/** 🧐️ The rules the schema cannot state, for a season that conforms to it: tissues, stages against the calendar, references, the parts and their geometry; the parts of a scale must reach the plant or the ground all together ({@link detachmentIssues} then judges each moment). */
export function seasonIssues(asset: Asset, season: Season, calendar: HabitatDocument["habitat"]["calendar"] | undefined): string[] {
  const issues: string[] = [];
  const add = (issue: string): void => void issues.push(issue);
  const unique = (what: string, ids: readonly string[]): void => {
    for (const id of new Set(ids.filter((id, i) => ids.indexOf(id) !== i))) add(`${what} "${id}" is not unique`);
  };
  if (season.asset !== asset.id) add(`asset "${season.asset}" is not "${asset.id}"`);
  const own = new Set(asset.materials.map((m) => m.id));
  const materials = new Set([...own, ...season.materials.map((m) => m.id)]);
  unique("material", [...asset.materials.map((m) => m.id), ...season.materials.map((m) => m.id)]);
  unique("tissue", season.tissues.map((t) => t.id));
  unique("part", season.parts.map((p) => p.id));
  unique("stage body", season.stages.map((s) => s.stage));
  for (const id of own) if (season.colours[id] === undefined) add(`colours: the material "${id}" of the plant has no daylight colour`);
  for (const id of Object.keys(season.colours)) if (!own.has(id)) add(`colours: "${id}" is no material of the plant`);
  const bones = new Set(asset.rig.bones.map((b) => b.id));
  const regions = new Set(asset.thermal.regions.map((r) => r.id));
  const volumes = SCALE_DENOMINATORS.flatMap((d) => {
    const volume = asset.volumes[`${d}`];
    return volume.status === "authored" ? [{ d, body: volume.body }] : [];
  });
  for (const tissue of season.tissues) {
    for (const id of tissue.materials) if (!own.has(id)) add(`tissue ${tissue.id}: "${id}" is no material of the plant`);
    for (const id of tissue.regions ?? []) if (!regions.has(id)) add(`tissue ${tissue.id}: unknown region "${id}"`);
    if (!volumes.some(({ body }) => body.some((solid) => holdsSolid(tissue, solid)))) add(`tissue ${tissue.id}: no solid of the body belongs to it`);
  }
  for (const { d, body } of volumes) {
    const twice = body.filter((solid) => season.tissues.filter((t) => holdsSolid(t, solid)).length > 1);
    if (twice.length > 0) add(`tissues overlap at 1:${d}: ${twice.length} solids, e.g. "${twice[0]!.id}"`);
  }
  const tissues = new Set(season.tissues.map((t) => t.id));
  const parts = new Set(season.parts.map((p) => p.id));
  const look = (where: string, material: string | readonly string[] | undefined): void => {
    for (const id of material === undefined ? [] : typeof material === "string" ? [material] : material) if (!materials.has(id)) add(`${where}: unknown material "${id}"`);
  };
  const stages = new Set(season.stages.map((s) => s.stage));
  if (calendar !== undefined) {
    const ids = calendar.map((stage) => stage.id);
    for (const id of ids) if (!stages.has(id)) add(`no stage body for the calendar stage "${id}"`);
    for (const id of stages) if (!ids.includes(id)) add(`stage body "${id}" is no stage of the habitat calendar (${ids.join(", ")})`);
    for (const stage of season.stages) {
      const title = calendar.find((entry) => entry.id === stage.stage)?.title;
      if (title !== undefined && (title.en !== stage.title.en || title.de !== stage.title.de)) add(`stage ${stage.stage}: the title is not the calendar's ("${title.en}" / "${title.de}")`);
    }
  }
  const posed = new Set(asset.poses.map((pose) => pose.id));
  if (season.poses[asset.presentation.defaultPose] === undefined) add(`poses: the default pose "${asset.presentation.defaultPose}" has no season-free title`);
  for (const [id, title] of Object.entries(season.poses)) {
    if (!posed.has(id)) add(`poses: unknown pose "${id}"`);
    if (names(title)) add(`poses.${id}: "${title.en}" / "${title.de}" names a season; a pose that is a season or its load is left out`);
  }
  if (names(asset.summary) && season.summary === undefined) add(`summary: the summary of the plant names a season, give a season-free one ("${asset.summary.en.slice(0, 80)}…")`);
  for (const clip of asset.clips) if (names(clip.title)) add(`clip ${clip.id}: its title "${clip.title.en}" names a season`);
  for (const stage of season.stages) {
    for (const id of tissues) if (stage.tissues[id] === undefined) add(`stage ${stage.stage}: the tissue "${id}" is not listed`);
    for (const [id, value] of Object.entries(stage.tissues)) {
      if (!tissues.has(id)) add(`stage ${stage.stage}: unknown tissue "${id}"`);
      look(`stage ${stage.stage}, tissue ${id}`, value.material);
    }
    if (stage.pose !== undefined && !posed.has(stage.pose)) add(`stage ${stage.stage}: unknown pose "${stage.pose}"`);
    for (const [id, value] of Object.entries(stage.parts)) {
      if (!parts.has(id)) add(`stage ${stage.stage}: unknown part "${id}"`);
      look(`stage ${stage.stage}, part ${id}`, value.material);
    }
  }
  for (const kind of WEATHER_KINDS) {
    const weather = season.weather[kind];
    for (const [id, value] of Object.entries(weather?.tissues ?? {})) {
      if (!tissues.has(id)) add(`weather ${kind}: unknown tissue "${id}"`);
      look(`weather ${kind}, tissue ${id}`, value.material);
    }
    if (weather?.pose !== undefined && !posed.has(weather.pose)) add(`weather ${kind}: unknown pose "${weather.pose}"`);
    for (const id of weather?.parts ?? []) if (!parts.has(id)) add(`weather ${kind}: unknown part "${id}"`);
    for (const [id, named] of Object.entries(weather?.stages ?? {})) {
      if (!(weather?.parts ?? []).includes(id)) add(`weather ${kind}: stages name "${id}", which it does not add`);
      for (const stage of named) if (!stages.has(stage)) add(`weather ${kind}, part ${id}: unknown stage "${stage}"`);
    }
    for (const [id, value] of Object.entries(weather?.looks ?? {})) {
      if (!parts.has(id)) add(`weather ${kind}: unknown part "${id}"`);
      look(`weather ${kind}, part ${id}`, value.material);
    }
  }
  const shown = new Set([...season.stages.flatMap((s) => Object.keys(s.parts)), ...WEATHER_KINDS.flatMap((k) => season.weather[k]?.parts ?? [])]);
  for (const id of parts) if (!shown.has(id)) add(`part ${id}: no stage and no weather shows it`);
  const profile = DEFAULT_PRINT_PROFILE ?? PRINT_PROFILES.profiles[0]!;
  const quality = qualityOf(asset);
  const sound = new Map<ScaleDenominator, { readonly part: string; readonly solids: readonly VolumeSolid[] }[]>();
  for (const part of season.parts) {
    if (part.region !== undefined && !regions.has(part.region)) add(`part ${part.id}: unknown region "${part.region}"`);
    if (part.tissue !== undefined && !tissues.has(part.tissue)) add(`part ${part.id}: unknown tissue "${part.tissue}"`);
    for (const d of SCALE_DENOMINATORS) {
      const scale = part.scales[`${d}`];
      const volume = asset.volumes[`${d}`];
      const body: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
      const where = `part ${part.id} at 1:${d}`;
      unique(`${where}: solid`, [...body.map((s) => s.id), ...season.parts.flatMap((p) => p.scales[`${d}`].body.map((s) => s.id))]);
      let broken = !finite(scale);
      if (broken) add(`${where}: a number is not finite`);
      for (const solid of scale.body) {
        if (!materials.has(solid.material)) add(`${where}, ${solid.id}: unknown material "${solid.material}"`);
        for (const bone of [solid.bone, ...(solid.weights ?? []).map((w) => w.bone)]) if (!bones.has(bone)) (add(`${where}, ${solid.id}: unknown bone "${bone}"`), (broken = true));
        if (broken) continue;
        try {
          const { lo, hi } = measureOf(solid, quality);
          const extents = [0, 1, 2].map((k) => hi[k]! - lo[k]!).sort((a, b) => b - a);
          const feature = (profile.minFeatureMm * d) / 1000;
          if (!finite(extents)) (add(`${where}, ${solid.id}: the geometry is not finite`), (broken = true));
          else if (extents[0]! < feature - 1e-9 || (extents[1]! < feature - 1e-9 && solid.slender !== true && solid.sheet !== true)) add(`${where}, ${solid.id}: ${extents.map((e) => (e * 1000).toFixed(1)).join(" x ")} mm is below the printable ${(feature * 1000).toFixed(0)} mm (declare slender or sheet, or leave it out at this scale)`);
        } catch (error) {
          broken = true;
          add(`${where}, ${solid.id}: ${(error as Error).message}`);
        }
      }
      for (const [view, strokes] of Object.entries(scale.strokes ?? {})) for (const stroke of strokes) if (!bones.has(stroke.bone)) add(`${where}: stroke "${stroke.id}" (${view}) is on the unknown bone "${stroke.bone}"`);
      if (!broken && scale.body.length > 0 && volume.status === "authored") sound.set(d, [...(sound.get(d) ?? []), { part: part.id, solids: scale.body }]);
    }
  }
  for (const [d, entries] of sound) {
    const volume = asset.volumes[`${d}`];
    if (volume.status !== "authored") continue;
    const loose = new Set(detached(asset, volume.body, entries.flatMap((entry) => entry.solids), (profile.minFeatureMm * d) / 1000));
    for (const { part, solids } of entries) {
      const own = solids.filter((solid) => loose.has(solid.id)).map((solid) => solid.id);
      if (own.length > 0) add(`part ${part} at 1:${d}: ${own.length} solids touch neither the plant nor an attached part: ${own.slice(0, 6).join(", ")}`);
    }
  }
  return issues;
}

/** 🪂️ The attachment rule on the seasoned bodies: at every eighth of every stage and every scale, a thinned or resized solid and every shown part solid must still reach the plant. Solids the authored plant already has loose are not reported. */
export function detachmentIssues(asset: Asset, season: Season, scales: readonly ScaleDenominator[] = SCALE_DENOMINATORS, stages?: readonly string[]): string[] {
  const issues: string[] = [];
  const quality = qualityOf(asset);
  for (const d of scales) {
    const volume = asset.volumes[`${d}`];
    if (volume.status !== "authored") continue;
    const gap = (DEFAULT_PRINT_PROFILE.minFeatureMm * d) / 1000;
    const solids = volume.body;
    const parts = season.parts.map((part) => ({ part, solids: part.scales[`${d}`].body }));
    const { tissueOf } = membersOf(solids, season.tissues);
    const loose = new Set(detached(asset, solids.filter((solid) => !tissueOf.has(solid.id)), solids.filter((solid) => tissueOf.has(solid.id)), gap));
    const seen = new Set<string>();
    for (const stage of season.stages.filter((body) => stages === undefined || stages.includes(body.stage)))
      for (let step = 0; step <= SEASON_STEPS; step++) {
        const looks = appearancesOf(season, { stage: stage.stage, progress: step / SEASON_STEPS, snow: 0, drought: 0, frost: 0 }, new Palette(asset.materials, season));
        const key = JSON.stringify([[...looks.tissues], [...looks.parts]].map((entries) => entries.map(([id, look]) => [id, look.share, look.size, look.girth])));
        if (seen.has(key)) continue;
        seen.add(key);
        const body = seasonBody(solids, parts, season.tissues, looks, quality, (solid, material) => ({ ...solid, material }), attachedAt(asset, season, solids, parts, d));
        const reshaped = (solid: VolumeSolid): boolean => {
          const tissue = body.tissueOf.get(solid.id);
          const look = tissue === undefined ? undefined : looks.tissues.get(tissue.id)!;
          return look !== undefined && (look.share < 1 || look.size !== 1 || look.girth !== 1);
        };
        const added = new Set(body.added.map((entry) => entry.solid.id));
        const moving = body.body.filter((solid) => added.has(solid.id) || reshaped(solid));
        const still = body.body.filter((solid) => !added.has(solid.id) && !reshaped(solid));
        const fallen = detached(asset, still, moving, gap).filter((id) => !loose.has(id));
        if (fallen.length > 0) issues.push(`stage ${stage.stage}, progress ${step}/${SEASON_STEPS}, 1:${d}: ${fallen.length} solids are detached: ${fallen.slice(0, 6).join(", ")}`);
      }
  }
  return issues;
}

/** 🎭️ The swatch rules: every swatch named is one of its style, keyed by a material of the plant or the season. */
export function swatchIssues(asset: Asset, season: Season): string[] {
  const issues: string[] = [];
  const materials = new Set([...asset.materials, ...season.materials].map((m) => m.id));
  for (const style of RENDITION_STYLE_IDS) {
    const named = season.swatches[style];
    if (named === undefined) continue;
    const entry = read<StyleDocument>(join(ROOT, "🗂️catalog/🎭️styles", style, "🔣️.json")).style;
    if (entry.rendition !== "file") continue;
    for (const [material, swatch] of Object.entries(named)) {
      if (!materials.has(material)) issues.push(`swatches.${style}: unknown material "${material}"`);
      if (entry.swatches[swatch] === undefined) issues.push(`swatches.${style}.${material}: "${swatch}" is no swatch of the style`);
    }
    for (const material of season.materials) if (named[material.id] === undefined) issues.push(`swatches.${style}: the seasonal material "${material.id}" has no swatch`);
  }
  return issues;
}

/** 🩶️ The drawing rules, judged in the middle of every stage and of the first one in every weather: no filled shape may be left without a material that has a colour, which would draw it in the grey of its tone, and no filled authored shape of a leaf or flower material may stay when none of the solids it depicts is shown. */
export function greyIssues(asset: Asset, season: Season, scales: readonly ScaleDenominator[] = SCALE_DENOMINATORS, stages?: readonly string[]): string[] {
  const issues: string[] = [];
  const leafy = new Set(asset.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.material));
  for (const [i, stage] of season.stages.filter((body) => stages === undefined || stages.includes(body.stage)).entries())
    for (const weather of i === 0 ? [0, 1] : [0]) {
      const progress = 0.5;
      const made = seasonedAsset(asset, season, { stage: stage.stage, progress, snow: weather, drought: weather, frost: weather });
      const coloured = new Set(made.materials.flatMap((material) => (material.colour === undefined ? [] : [material.id])));
      for (const d of scales) {
        const representation = made.representations[`${d}`];
        if (representation.status !== "authored") continue;
        const grey = PLANAR_VIEWPOINTS.flatMap((view) => (representation.geometry[view] ?? []).filter((shape) => shape.filled && shape.mask !== true && !coloured.has(shape.material ?? "")).map((shape) => `${view}/${shape.id}`));
        if (grey.length > 0) issues.push(`stage ${stage.stage}, progress ${progress}${weather > 0 ? " in every weather" : ""}, 1:${d}: ${grey.length} filled shapes stay grey: ${grey.slice(0, 5).join(", ")}`);
        const [authored, volume, own] = [asset.volumes[`${d}`], made.volumes[`${d}`], asset.representations[`${d}`]];
        if (authored.status !== "authored" || volume.status !== "authored" || own.status !== "authored") continue;
        const there = new Set(volume.body.map((solid) => solid.id));
        const stale = PLANAR_VIEWPOINTS.flatMap((view) => {
          const before = new Set(own.geometry[view] ?? []);
          return (representation.geometry[view] ?? []).filter((shape) => {
            if (!shape.filled || shape.kind === "body" || !leafy.has(shape.material ?? "")) return false;
            const source = [...before].find((other) => other.id === shape.id);
            const under = source === undefined ? [] : bearersOf(authored.body, source, shape.material);
            return under.length > 0 && !under.some((solid) => there.has(solid.id));
          }).map((shape) => `${view}/${shape.id}`);
        });
        if (stale.length > 0) issues.push(`stage ${stage.stage}, 1:${d}: ${stale.length} leaf or flower shapes outlive their solids: ${stale.slice(0, 5).join(", ")}`);
      }
    }
  return issues;
}

/** 🎭️ The rendition files of a plant with the registry entry of their style. */
export function renditionsOf(id: string): readonly { readonly entry: Extract<StyleDocument["style"], { rendition: "file" }>; readonly rendition: RenditionDocument["rendition"] }[] {
  return RENDITION_STYLE_IDS.flatMap((style) => {
    const path = join(VEGETATION, id, "🎭️styles", style, "🔣️.json");
    const entry = read<StyleDocument>(join(ROOT, "🗂️catalog/🎭️styles", style, "🔣️.json")).style;
    return existsSync(path) && entry.rendition === "file" ? [{ entry, rendition: read<RenditionDocument>(path).rendition }] : [];
  });
}

const middleOf = (stage: string): SeasonState => ({ stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
/** 🌿️ The ids of the solids of a scale that regions of some kinds cover: those of the plant in the material of such a region and those of the parts that belong to one. */
function solidsLike(asset: Asset, season: Season, kinds: RegExp, d: ScaleDenominator): ReadonlySet<string> {
  const regions = asset.thermal.regions.filter((region) => kinds.test(region.kind));
  const [ids, own] = [new Set(regions.map((region) => region.id)), new Set(regions.map((region) => region.material))];
  const volume = asset.volumes[`${d}`];
  return new Set([
    ...(volume.status === "authored" ? volume.body.filter((solid) => own.has(solid.material)) : []),
    ...season.parts.filter((part) => part.region !== undefined && ids.has(part.region)).flatMap((part) => part.scales[`${d}`].body),
  ].map((solid) => solid.id));
}

/** 🫥️ The foliage rule: foliage the plant has dropped is in no style. In the middle of every stage and at every scale, no rendition keeps a leaf or flower solid whose counterparts in the plant are all gone ({@link outliving}), and where the plant shows no foliage at all, no rendition draws a filled shape of leaves. */
export function outlivedIssues(asset: Asset, season: Season, stages?: readonly string[], scales: readonly ScaleDenominator[] = SCALE_DENOMINATORS): string[] {
  const leafy = new Set(asset.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.material));
  const renditions = renditionsOf(asset.id);
  return (stages ?? season.stages.map((body) => body.stage)).flatMap((stage) => {
    const state = middleOf(stage);
    const made = seasonedAsset(asset, season, state);
    return scales.flatMap((d) => {
      const [authored, now] = [asset.volumes[`${d}`], made.volumes[`${d}`]];
      if (authored.status !== "authored" || now.status !== "authored") return [];
      const left = new Set(now.body.map((solid) => solid.id));
      const bare = ![...solidsLike(asset, season, LEAFY_KINDS, d)].some((id) => left.has(id));
      return renditions.flatMap(({ entry, rendition }) => {
        const own = rendition.volumes[`${d}`];
        if (own === undefined) return [];
        const seasoned = seasonedRendition(rendition, asset, season, state);
        const stay = outliving(authored.body, left, own.body, new Set(seasoned.volumes[`${d}`]!.body.map((solid) => solid.id)), leafy);
        const where = `style ${entry.id}, stage ${stage}, 1:${d}`;
        const kept = stay.length === 0 ? [] : [`${where}: ${stay.length} masses of dropped foliage stay: ${stay.slice(0, 5).join(", ")}`];
        if (!bare) return kept;
        const worn = new Map(own.body.map((solid) => [solid.id, solid.material]));
        const others = new Set(own.body.filter((solid) => !leafy.has(solid.material)).map((solid) => solid.swatch));
        const green = new Set(own.body.filter((solid) => leafy.has(solid.material) && !others.has(solid.swatch)).map((solid) => solid.swatch));
        const leaves = PLANAR_VIEWPOINTS.flatMap((view) => (seasoned.representations[`${d}`]?.geometry[view] ?? []).filter((shape) => shape.filled && shape.role !== "ground" && shape.kind !== "body" && (leafy.has(shape.material ?? worn.get(shape.id) ?? "") || (shape.material === undefined && !worn.has(shape.id) && green.has(shape.swatch)))).map((shape) => `${view}/${shape.id}`));
        return leaves.length === 0 ? kept : [...kept, `${where}: ${leaves.length} leaf shapes in a stage without foliage: ${leaves.slice(0, 5).join(", ")}`];
      });
    });
  });
}

/** 🪵️ How tall wood must stand on paper, in millimetres, to be a stem and not the mat of a tuft. */
const SHORTEST_STEM_MM = 1;

/** 🪵️ The stem rule: where the plant shows wood from the ground up in elevation, every style draws something over it at every height but the last tenth, where single twig ends stand ({@link stemGaps}), in the middle of every stage. */
export function groundedIssues(asset: Asset, season: Season, stages?: readonly string[], scale: ScaleDenominator = 100): string[] {
  const wood = solidsLike(asset, season, /bark|stem/, scale);
  const barked = new Set(asset.thermal.regions.filter((region) => /bark|stem/.test(region.kind)).map((region) => region.id));
  const selector = { kind: "scale", scale: { denominator: scale } } as const;
  const renditions = renditionsOf(asset.id).filter(({ rendition }) => rendition.representations[`${scale}`] !== undefined);
  return (stages ?? season.stages.map((body) => body.stage)).flatMap((stage) => {
    const state = middleOf(stage);
    const made = seasonedAsset(asset, season, state);
    if (made.representations[`${scale}`].status !== "authored") return [];
    const query = { kind: "pose", pose: made.presentation.defaultPose } as const;
    const standing = evaluate(made, query, selector).shapes.elevation.filter(({ shape }) => shape.role !== "ground");
    const stem = standing.filter(({ shape }) => shape.filled && (shape.kind === "body" ? shape.of.some((id) => wood.has(id)) : wood.has(shape.id) || [shape.region ?? [], shape.regions ?? []].flat().some((id) => barked.has(id)))).map(({ rings }) => rings);
    const top = Math.max(0, ...stem.flatMap((rings) => rings.flatMap((ring) => ring.map((point) => point.y))));
    if (top * 1000 < SHORTEST_STEM_MM * scale) return [];
    return renditions.flatMap(({ entry, rendition }) => {
      const drawn = evaluate(made, query, selector, { style: entry, rendition: seasonedRendition(rendition, asset, season, state) }).shapes.elevation.filter(({ shape }) => shape.role !== "ground" && shape.mask !== true).map(({ rings }) => rings);
      const gaps = stemGaps(stem, drawn, 0.9 * top);
      return gaps.length === 0 ? [] : [`style ${entry.id}, stage ${stage}, 1:${scale}: no stem at ${gaps.length} heights from ${gaps[0]!.toFixed(2)} m to ${gaps.at(-1)!.toFixed(2)} m`];
    });
  });
}

/** 🖊️ The pen rule: no shape of a rendition states a pen thinner than prints ({@link thinPens}). */
export const penIssues = (asset: Asset): string[] => renditionsOf(asset.id).flatMap(({ entry, rendition }) => Object.values(rendition.representations).flatMap(({ denominator, geometry }) => PLANAR_VIEWPOINTS.flatMap((view) => {
  const thin = thinPens(geometry[view]);
  return thin.length === 0 ? [] : [`style ${entry.id}, 1:${denominator}, ${view}: ${thin.length} pens under ${THINNEST_PEN_MM} mm: ${thin.slice(0, 5).join(", ")}`];
})));

/** 🎭️ The style rule: the plant draws in every rendition style it has. Each style draws the planar views at 1:100 in the middle of one stage, the styles spread over the year; `stages` draws every style in each of them instead. */
export function styleIssues(asset: Asset, season: Season, stages?: readonly string[], scale: ScaleDenominator = 100): string[] {
  const issues: string[] = [];
  const selector = { kind: "scale", scale: { denominator: scale } } as const;
  for (const [i, style] of RENDITION_STYLE_IDS.entries()) {
    const path = join(VEGETATION, asset.id, "🎭️styles", style, "🔣️.json");
    const entry = read<StyleDocument>(join(ROOT, "🗂️catalog/🎭️styles", style, "🔣️.json")).style;
    if (entry.rendition !== "file" || !existsSync(path)) continue;
    const rendition = read<RenditionDocument>(path).rendition;
    for (const stage of stages ?? [season.stages[Math.floor(((i + 0.5) * season.stages.length) / RENDITION_STYLE_IDS.length)]!.stage]) {
      try {
        const state = { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 };
        const made = seasonedAsset(asset, season, state);
        const evaluated = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector, { style: entry, rendition: seasonedRendition(rendition, asset, season, state) });
        for (const viewpoint of PLANAR_VIEWPOINTS) depict(evaluated, { ...defaultDepictionOptions(style, "light-solid", "en", scale, viewpoint), representation: selector });
      } catch (error) {
        issues.push(`style ${style}, stage ${stage}, 1:${scale}: ${(error as Error).message}`);
      }
    }
  }
  return issues;
}

/** 🧪️ Runs one state of one scale through the pipeline; returns the milliseconds of every step. */
export async function runState(asset: Asset, season: Season, state: SeasonState, scale: ScaleDenominator): Promise<Readonly<Record<string, number>>> {
  const times: Record<string, number> = {};
  const clock = async <T>(name: string, work: () => T | Promise<T>): Promise<T> => {
    const from = performance.now();
    try {
      return await work();
    } catch (error) {
      throw new Error(`${name}: ${(error as Error).message}`);
    } finally {
      times[name] = (times[name] ?? 0) + performance.now() - from;
    }
  };
  const query = { kind: "pose", pose: asset.presentation.defaultPose } as const;
  const selector = { kind: "scale", scale: { denominator: scale } } as const;
  const key = `${scale}` as const;
  const seasoned = await clock("transform", () => {
    const made = seasonedAsset(asset, season, state);
    void made.volumes[key];
    const representation = made.representations[key];
    if (representation.status === "authored") for (const view of PLANAR_VIEWPOINTS) void representation.geometry[view];
    return made;
  });
  if (seasoned.representations[key].status === "authored") {
    const evaluated = await clock("evaluate", () => evaluate(seasoned, query, selector));
    await clock("depict", () => {
      for (const viewpoint of VIEWPOINTS) depict(evaluated, { ...defaultDepictionOptions("realistic", "light-solid", "en", scale, viewpoint), representation: selector });
    });
    await clock("structure", () => solveStructure(evaluated));
  }
  await clock("thermal", () => solveThermalAt(seasoned, query));
  if (seasoned.volumes[key].status === "authored")
    for (const view of ["light-solid", "thermal"] as const) await clock("model", () => modelOf(seasoned, { style: "realistic", scale, view, poses: [seasoned.presentation.defaultPose], clips: [], flowGeometry: false }));
  return times;
}

/** ▶️ The command; returns the number of failures. */
export async function runCheck(argv: readonly string[], log: (line: string) => void = console.log): Promise<number> {
  const { values } = parseArgs({ args: [...argv], options: { asset: { type: "string" }, season: { type: "string" }, stage: { type: "string" }, scale: { type: "string" }, snow: { type: "string" }, drought: { type: "string" }, frost: { type: "string" }, static: { type: "boolean" }, attach: { type: "boolean" }, quiet: { type: "boolean" } } });
  if (values.asset === undefined) throw new Error("--asset <id> is required / --asset <id> ist erforderlich");
  const asset = plantOf(values.asset);
  const path = values.season === undefined ? seasonPath(values.asset) : resolve(values.season);
  const bytes = statSync(path).size;
  const document = read<SeasonDocument>(path);
  const failures: string[] = seasonValidator()(document);
  if (bytes > SEASON_BYTES) failures.push(`the file has ${(bytes / 1048576).toFixed(2)} MB, at most ${SEASON_BYTES / 1048576} MB`);
  if (failures.length === 0) {
    const calendar = calendarOf(values.asset);
    if (calendar === undefined) log("note: no habitat file, the stages are not compared with a calendar");
    failures.push(...seasonIssues(asset, document.season, calendar), ...swatchIssues(asset, document.season));
    if (failures.length === 0) failures.push(...greyIssues(asset, document.season, values.scale === undefined ? SCALE_DENOMINATORS : values.scale.split(",").map((s) => Number(s) as ScaleDenominator), values.stage?.split(",")));
    if (failures.length === 0) failures.push(...detachmentIssues(asset, document.season, values.scale === undefined ? SCALE_DENOMINATORS : values.scale.split(",").map((s) => Number(s) as ScaleDenominator), values.stage?.split(",")));
    if (failures.length === 0 && values.static !== true) failures.push(...styleIssues(asset, document.season, values.stage?.split(",")), ...outlivedIssues(asset, document.season, values.stage?.split(",")), ...groundedIssues(asset, document.season, values.stage?.split(",")), ...penIssues(asset));
  }
  for (const failure of failures) log(`FAIL ${failure}`);
  log(`${values.asset}: ${(bytes / 1024).toFixed(0)} kB, ${failures.length} rule failures`);
  if (values.static === true || failures.some((failure) => failure.startsWith("schema"))) return failures.length;
  const season = document.season;
  const stages = values.stage === undefined ? season.stages.map((s) => s.stage) : values.stage.split(",");
  const scales = values.scale === undefined ? [...SCALE_DENOMINATORS].reverse() : values.scale.split(",").map((s) => Number(s) as ScaleDenominator);
  const weather = { snow: Number(values.snow ?? 0), drought: Number(values.drought ?? 0), frost: Number(values.frost ?? 0) };
  const extremes = values.snow === undefined && values.drought === undefined && values.frost === undefined && values.stage === undefined;
  await loadAxonometric();
  let broken = 0;
  const states: SeasonState[] = [...stages.map((stage) => ({ stage, progress: 0.5, ...weather })), ...(extremes ? [{ stage: stages[0]!, progress: 1, snow: 1, drought: 1, frost: 1 }] : [])];
  for (const state of states)
    for (const scale of scales) {
      const label = `${state.stage}${state.snow + state.drought + state.frost > 0 ? ` snow=${state.snow} drought=${state.drought} frost=${state.frost}` : ""} 1:${scale}`;
      try {
        const times = await runState(asset, season, state, scale);
        if (values.quiet !== true) log(`ok   ${label.padEnd(44)} ${Object.entries(times).map(([name, ms]) => `${name} ${ms.toFixed(0)} ms`).join(", ")}`);
      } catch (error) {
        broken++;
        log(`FAIL ${label}: ${(error as Error).message}`);
      }
    }
  log(`${values.asset}: ${states.length} states x ${scales.length} scales, ${broken} failed`);
  return failures.length + broken;
}

if (import.meta.main) process.exitCode = (await runCheck(process.argv.slice(2))) === 0 ? 0 : 1;
