/** 🍂️ The season transform: a plant (or a rendition of it) as it looks in one stage of its year and in its weather, as a plain {@link Asset} that everything downstream evaluates, depicts, solves and exports like any other. Scales and views are computed when they are read; results are kept per asset and quantised state.
 *
 * Pose titles and the summary of a seasoned asset name its stage, never the season it was authored in.
 *
 * @see ../../🧬️schema/🍂️season/🟦️.ts — the season file
 * @see ./🩺️check/🟦️.ts — its validator
 * @see ../../🧫️fixtures/🍂️season/🔣️.json — language-agnostic cases
 */
import { derived } from "../🖨️representation/🧬️variant/🟦️.ts";
import { PLANAR_VIEWPOINTS, SCALE_DENOMINATORS, type AppliedLoad, type Asset, type AuthoredRepresentation, type AuthoredVolume, type PlanarViewpoint, type RepresentationKey, type ScaleVolume, type Shape, type Slug, type Vector3, type VolumeSolid } from "../../🧬️schema/🟦️.ts";
import type { Part, Season, Tissue } from "../../🧬️schema/🍂️season/🟦️.ts";
import type { Rendition, RenditionRepresentation, RenditionShape, StyleVolume, StyleVolumeSolid } from "../../🧬️schema/🎭️style/🟦️.ts";
import { restFrames } from "../🦴️rig/🟦️.ts";
import { DEFAULT_PRINT_PROFILE } from "../🖨️representation/🧾️profiles/🟦️.ts";
import { qualityOf } from "../🧊️volume/⏱️job/🟦️.ts";
import { LEAFY_KINDS, Palette, appearancesOf, heirsOf, poseOf, quantised, stateKey, type SeasonState } from "./🎚️state/🟦️.ts";
import { membersOf, paintedAs, partMembersOf, seasonBody, type Redress, type SeasonedBody } from "./🧱️body/🟦️.ts";
import { attachmentsOf, detached, worldMeshes } from "./🧲️attachment/🟦️.ts";
import { kinOf, organKeyOf, organsOf, standingFor, tissueOfSolid, type Kin, type Organ } from "./🧫️tissue/🟦️.ts";
import { seasonShapes, type DrawingContext, type Painting } from "./✏️drawing/🟦️.ts";
import { seasonPhysics } from "./🌡️physics/🟦️.ts";
import { measureOf } from "./🧊️solids/🟦️.ts";

export { SEASON_STEPS, quantised, type SeasonState } from "./🎚️state/🟦️.ts";
export { BARE_AREA, BARE_DRAG, BARE_SNOW, INTERCEPTED_SNOW_PA, LEAF_MASS_KGM2 } from "./🌡️physics/🟦️.ts";
export { hashOf, holdsSolid, kinOf, organKeyOf, organsOf, ranksOf, standingFor, tissueOfShape, tissueOfSolid } from "./🧫️tissue/🟦️.ts";

/** 🧠️ How many states of one plant are kept. */
export const SEASON_CACHE_STATES = 32;

type Cache<T> = WeakMap<object, WeakMap<Season, Map<string, T>>>;

const ASSETS: Cache<Asset> = new WeakMap();
const RENDITIONS = new WeakMap<object, Cache<Rendition>>();

function cached<T>(cache: Cache<T>, owner: object, season: Season, state: SeasonState, make: (state: SeasonState) => T): T {
  const now = quantised(state);
  const key = stateKey(now);
  let seasons = cache.get(owner);
  if (seasons === undefined) cache.set(owner, (seasons = new WeakMap()));
  let states = seasons.get(season);
  if (states === undefined) seasons.set(season, (states = new Map()));
  const hit = states.get(key);
  if (hit !== undefined) {
    states.delete(key);
    states.set(key, hit);
    return hit;
  }
  const made = make(now);
  states.set(key, made);
  if (states.size > SEASON_CACHE_STATES) states.delete(states.keys().next().value!);
  return made;
}

/** 🦥️ A record with the keys of another whose values are made when first read. */
function lazy<T extends object>(source: T, make: (value: T[keyof T], key: keyof T & string) => T[keyof T]): T {
  const out = {} as T;
  for (const key of Object.keys(source) as (keyof T & string)[]) {
    let value: T[keyof T] | undefined;
    Object.defineProperty(out, key, { enumerable: true, configurable: true, get: () => (value ??= make(source[key], key)) });
  }
  return out;
}

const once = <K, V>(make: (key: K) => V): ((key: K) => V) => {
  const made = new Map<K, V>();
  return (key) => {
    let value = made.get(key);
    if (value === undefined) made.set(key, (value = make(key)));
    return value;
  };
};

function prepared(asset: Asset, season: Season, state: SeasonState): { readonly palette: Palette; readonly looks: ReturnType<typeof appearancesOf> } {
  const own = asset.materials;
  const bound = new Map(asset.thermal.regions.map((region) => [region.id, region.layers.at(-1)?.material ?? region.material]));
  const palette = new Palette(own, season);
  const looks = appearancesOf(season, state, palette, heirsOf(asset, season));
  for (const tissue of season.tissues) for (const material of [...tissue.materials, ...(tissue.regions ?? []).flatMap((id) => bound.get(id) ?? [])]) looks.tissues.get(tissue.id)!.dress(material);
  return { palette, looks };
}

/** 📏️ The finest scale a plant has a volume of: what the physics of every scale is measured on. */
const referenceOf = (asset: Asset): 50 | 100 | 200 | 500 | undefined => [...SCALE_DENOMINATORS].reverse().find((scale) => asset.volumes[`${scale}`].status === "authored");

const partsAt = (season: Season, key: RepresentationKey): readonly { readonly part: Part; readonly solids: readonly VolumeSolid[] }[] => season.parts.map((part) => ({ part, solids: part.scales[key].body }));

const ATTACHMENTS = new WeakMap<readonly VolumeSolid[], WeakMap<Season, ReadonlyMap<Organ<VolumeSolid>, Vector3>>>();

/** 🪢️ Where the part organs of a scale hang on the wood of a body (the solids of no tissue) and on the parts every stage shows, found when a part is first resized about its base. */
export function attachedAt<S extends VolumeSolid>(asset: Asset, season: Season, solids: readonly S[], parts: readonly { readonly part: Part; readonly solids: readonly S[] }[], denominator: number): (organ: Organ<S>) => Vector3 | undefined {
  return (organ) => {
    let seasons = ATTACHMENTS.get(solids);
    if (seasons === undefined) ATTACHMENTS.set(solids, (seasons = new WeakMap()));
    let found = seasons.get(season);
    if (found === undefined) {
      const { tissueOf } = membersOf(solids, season.tissues);
      const lasting = new Set<Organ<S>>();
      const organs = parts.flatMap(({ part, solids: own }) => {
        const members = [...new Set(partMembersOf(own).organOf.values())];
        if (season.stages.every((stage) => stage.parts[part.id] !== undefined && [stage.parts[part.id]!.share].flat().some((share) => share > 0))) for (const member of members) lasting.add(member);
        return members;
      });
      seasons.set(season, (found = attachmentsOf(asset, solids.filter((solid) => !tissueOf.has(solid.id)), organs, (DEFAULT_PRINT_PROFILE.minFeatureMm * denominator) / 1000, lasting) as ReadonlyMap<Organ<VolumeSolid>, Vector3>));
    }
    return found.get(organ as Organ<VolumeSolid>);
  };
}

const CARRIED = new WeakMap<readonly VolumeSolid[], WeakMap<Season, ReadonlySet<Slug>>>();

/** 🎈️ Which of some solids reach nothing of a body at a scale: the rule that leaves out weather parts whose carrier a state does not show. */
export const floatingIn = <S extends VolumeSolid>(asset: Asset, denominator: number) => (firm: readonly S[], loose: readonly S[]): ReadonlySet<Slug> => new Set(detached(asset, firm, loose, (DEFAULT_PRINT_PROFILE.minFeatureMm * denominator) / 1000));

const strokesAt = (season: Season, key: RepresentationKey) => (id: Slug) => season.parts.find((part) => part.id === id)?.scales[key].strokes;

function viewsOf<G extends Partial<Record<PlanarViewpoint, readonly Shape[]>>>(geometry: G, make: (shapes: readonly Shape[], viewpoint: PlanarViewpoint) => readonly Shape[]): G {
  const present = Object.fromEntries(PLANAR_VIEWPOINTS.flatMap((view) => (geometry[view] === undefined ? [] : [[view, geometry[view]]]))) as G;
  return lazy(present, (shapes, view) => make(shapes as readonly Shape[], view as PlanarViewpoint) as G[keyof G]);
}

const BODILESS: SeasonedBody = { body: [], solids: new Map(), removed: new Set(), tissueOf: new Map(), added: [], changed: false, organs: new Map() };

/** 🩹️ The material of a filled shape of the asset that names none: that of its thermal region (the outermost layer, the largest of merged regions), else the first of the tissue that claims it, else that of the solid of its name, else the one that covers most of the surface of the solids on its bone that the state shows, or on its bone or the nearest bone above with solids. */
export function fallbackIn(asset: Pick<Asset, "thermal" | "rig" | "materials">, solids: readonly VolumeSolid[], quality: ReturnType<typeof qualityOf>): NonNullable<Painting<VolumeSolid>["fallbackOf"]> {
  const regions = new Map(asset.thermal.regions.map((region) => [region.id, region]));
  const parent = new Map(asset.rig.bones.map((bone) => [bone.id, bone.parent]));
  const widest = (entries: Iterable<readonly [Slug, number]>): Slug | undefined => {
    const totals = new Map<Slug, number>();
    for (const [material, area] of entries) totals.set(material, (totals.get(material) ?? 0) + area);
    return [...totals].sort((a, b) => b[1] - a[1])[0]?.[0];
  };
  const onBone = once((bone: Slug): Slug | undefined => widest(solids.filter((solid) => solid.bone === bone).map((solid) => [solid.material, measureOf(solid, quality).area] as const)));
  const anywhere = once((_: null): Slug | undefined => widest(solids.map((solid) => [solid.material, measureOf(solid, quality).area] as const)) ?? asset.materials[0]?.id);
  const named = new Map(solids.map((solid) => [solid.id, solid.material]));
  return (shape, claimed, gone) => {
    const bound = [...(shape.region === undefined ? [] : [shape.region]), ...(shape.regions ?? [])].flatMap((id) => regions.get(id) ?? []).sort((a, b) => b.areaM2 - a.areaM2)[0];
    const material = bound === undefined ? claimed?.materials[0] : (bound.layers.at(-1)?.material ?? bound.material);
    if (material !== undefined) return material;
    const own = named.get(shape.id);
    if (own !== undefined) return own;
    const left = gone === undefined || gone.size === 0 ? undefined : widest(solids.filter((solid) => solid.bone === shape.bone && !gone.has(solid.id)).map((solid) => [solid.material, measureOf(solid, quality).area] as const));
    if (left !== undefined) return left;
    for (let bone: Slug | null | undefined = shape.bone; bone !== null && bone !== undefined; bone = parent.get(bone)) {
      const found = onBone(bone);
      if (found !== undefined) return found;
    }
    return anywhere(null);
  };
}

/** 🌿️ The materials of the leaf and flower regions of a plant. */
const leafyOf = (asset: Asset): ReadonlySet<Slug> => new Set(asset.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.material));

const ownRedress: Redress<VolumeSolid> = (solid, material) => ({ ...solid, material });

function seasonAsset(asset: Asset, season: Season, state: SeasonState): Asset {
  const { palette, looks } = prepared(asset, season, state);
  const quality = qualityOf(asset);
  const volumeOf = (key: RepresentationKey): AuthoredVolume | undefined => {
    const volume = asset.volumes[key];
    return volume.status === "authored" ? volume : undefined;
  };
  const bodyAt = once((key: RepresentationKey): SeasonedBody => {
    const [solids, parts] = [volumeOf(key)!.body, partsAt(season, key)];
    return seasonBody(solids, parts, season.tissues, looks, quality, ownRedress, attachedAt(asset, season, solids, parts, Number(key)), undefined, floatingIn(asset, Number(key)));
  });
  const volumes = lazy(asset.volumes as Record<RepresentationKey, ScaleVolume>, (volume, key): ScaleVolume => {
    if (volume.status !== "authored") return volume;
    const body = bodyAt(key);
    if (!body.changed) return volume;
    const stays = (entry: object): boolean => !("of" in entry) || !body.removed.has((entry as { of: Slug }).of);
    const thermal = volume.thermal.filter(stays);
    const warmed = body.added.flatMap(({ part, solid }) => (part.region === undefined ? [] : [{ id: `th-${solid.id}`, of: solid.id, region: part.region }]));
    return { ...volume, body: body.body, thermal: [...thermal, ...warmed], structure: volume.structure.filter(stays) };
  });
  const painting = once((key: RepresentationKey): Painting<VolumeSolid> => ({ materialOf: (shape) => shape.material, paintOf: (solid) => ({ material: solid.material }), repaint: (_shape, material) => ({ material }), fallbackOf: fallbackIn(asset, volumeOf(key)?.body ?? [], quality) }));
  let frames: DrawingContext<VolumeSolid>["frames"] | undefined;
  const representations = lazy(asset.representations as Asset["representations"], (representation, key) => {
    const volume = volumeOf(key as RepresentationKey);
    if (representation.status !== "authored") return representation;
    const geometry = viewsOf<AuthoredRepresentation["geometry"]>(representation.geometry, (shapes, view) => {
      frames ??= Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, solved]) => [id, solved.frame]));
      return seasonShapes({ asset, denominator: representation.denominator, quality, frames, authored: volume?.body ?? [], tissues: season.tissues, looks: looks.tissues, body: volume === undefined ? BODILESS : bodyAt(key as RepresentationKey), strokes: strokesAt(season, key as RepresentationKey), painting: painting(key as RepresentationKey), leafy: leafyOf(asset) }, shapes, view);
    });
    return { ...representation, geometry };
  });
  const scale = referenceOf(asset);
  const physics = scale === undefined ? undefined : (() => {
    const body = bodyAt(`${scale}`);
    return body.changed || state.snow > 0 ? seasonPhysics({ asset, reference: volumeOf(`${scale}`)!, body, looks, quality, snow: state.snow }) : undefined;
  })();
  const shown = poseOf(season, state);
  const poses = posesOf(season, state, physics?.poses ?? asset.poses, shown);
  const presentation = shown === undefined ? asset.presentation : { ...asset.presentation, defaultPose: shown };
  return { ...asset, ...physics, ...(season.summary === undefined ? {} : { summary: season.summary }), poses, presentation, materials: palette.materials, volumes: volumes as Asset["volumes"], representations };
}

/** 🧳️ The loads of a season of its own, which a pose that is not offered carries nowhere else. */
const SEASONAL_LOADS: ReadonlySet<AppliedLoad["kind"]> = new Set(["snow", "carried", "imposed", "live"]);

/** 🧍️ The poses of a state: the listed ones are offered as "<stage>, <pose>" with the notes of the stage, the one the state is shown in too (as "<stage>" alone when unlisted), the others remain evaluable key poses without the loads of their season. The snow an authored pose carries is as strong as the snow of the state when the pose is the one shown. */
function posesOf(season: Season, state: SeasonState, poses: Asset["poses"], shown: Slug | undefined): Asset["poses"] {
  const stage = season.stages.find((candidate) => candidate.stage === state.stage)!;
  return poses.map((pose) => {
    const title = season.poses[pose.id];
    if (title === undefined && pose.id !== shown) return { ...pose, key: true, loads: pose.loads.filter((load) => !SEASONAL_LOADS.has(load.kind) || load.id.startsWith("season-")) };
    const { key: _key, ...offered } = pose;
    const loads = pose.id !== shown ? pose.loads : pose.loads.flatMap((load) => (load.kind !== "snow" || load.id.startsWith("season-") ? [load] : state.snow > 0 ? [strengthened(load, state.snow)] : []));
    return { ...offered, loads, title: title === undefined ? stage.title : { en: `${stage.title.en}, ${title.en}`, de: `${stage.title.de}, ${title.de}` }, description: stage.notes };
  });
}

/** 🏋️ A load with every force scaled. */
function strengthened(load: AppliedLoad, k: number): AppliedLoad {
  if (k === 1) return load;
  const d = load.distributed;
  return { ...load, fxN: load.fxN * k, fyN: load.fyN * k, ...(load.fzN === undefined ? {} : { fzN: load.fzN * k }), ...(d === undefined ? {} : { distributed: { ...d, wxNPerM: d.wxNPerM * k, wyNPerM: d.wyNPerM * k, ...(d.wzNPerM === undefined ? {} : { wzNPerM: d.wzNPerM * k }) } }) };
}

/** 🍂️ The asset in a stage and weather. The authored stage without weather keeps the asset's own geometry and only adds the daylight colours; the same asset, season and quantised state give the same object. */
export function seasonedAsset(asset: Asset, season: Season, state: SeasonState): Asset {
  if (season.asset !== asset.id) throw new Error(`season of "${season.asset}" does not belong to "${asset.id}"`);
  return cached(ASSETS, asset, season, state, (now) => derived(seasonAsset(asset, season, now), asset));
}

const most = <T>(values: Iterable<T>): T | undefined => {
  const counts = new Map<T, number>();
  for (const value of values) counts.set(value, (counts.get(value) ?? 0) + 1);
  return [...counts].sort((a, b) => b[1] - a[1])[0]?.[0];
};

/** ☁️ From how many leaf masses of the plant on a mass of a rendition stands for several. */
export const STANDS_FOR_SEVERAL = 1.5;

/** ☁️ How a leaf mass of a rendition that stands for `each` masses of the plant wears a thinned tissue of `count` organs: where it stands for several, all of them stay and shrink instead of a few whole ones, so the crown opens evenly and the foliage in view is the same share (the square of the size); once the share leaves the plant no mass at all, the rendition keeps none either. */
export function standInLook<L extends { readonly share: number; readonly size: number }>(look: L, each: number, count: number): L {
  if (each < STANDS_FOR_SEVERAL || look.share <= 0 || look.share >= 1) return look;
  return look.share * count <= 0.5 ? { ...look, share: 0 } : { ...look, share: 1, size: look.size * Math.sqrt(look.share) };
}

/** 🌗️ The swatch a solid of a rendition wears in another material: its own, the light or shade tone it was drawn in, as long as the season paints both materials alike, else that of the new material. */
export const redyedIn = (before: Slug | undefined, after: Slug, own: Slug): Slug => (before === after ? own : after);

/** 🖌️ How the shapes of a rendition are read and painted: its shapes rarely name a material, so it is that of the solid of the same name, else of most solids of their swatch (on their bone). */
function renditionPainting(solids: readonly StyleVolumeSolid[], redyed: (from: Slug | undefined, to: Slug, own: Slug) => Slug): Painting<StyleVolumeSolid> {
  const byId = new Map(solids.map((solid) => [solid.id, solid]));
  const bySwatch = once((key: string) => {
    const [bone, swatch] = key.split("\n");
    return most(solids.filter((solid) => solid.swatch === swatch && (bone === "" || solid.bone === bone)).map((solid) => solid.material));
  });
  const materialOf: Painting<StyleVolumeSolid>["materialOf"] = (shape) => shape.material ?? byId.get(shape.id)?.material ?? bySwatch(`${shape.bone}\n${shape.swatch}`) ?? bySwatch(`\n${shape.swatch}`);
  return {
    materialOf,
    paintOf: (solid) => ({ material: solid.material, swatch: solid.swatch }),
    repaint: (shape, material) => ({ swatch: redyed(materialOf(shape), material, shape.swatch!), ...(shape.material === undefined ? {} : { material }) }),
  };
}

function seasonRendition(rendition: Rendition, asset: Asset, season: Season, state: SeasonState): Rendition {
  const { palette, looks } = prepared(asset, season, state);
  const quality = qualityOf(asset);
  const table = season.swatches[rendition.style] ?? {};
  const swatchFor = (material: Slug, own: Slug): Slug => palette.nearest(material).map((id) => table[id]).find((swatch) => swatch !== undefined) ?? own;
  const redyed = (from: Slug | undefined, to: Slug, own: Slug): Slug => redyedIn(from === undefined ? undefined : swatchFor(from, own), swatchFor(to, own), own);
  const redress: Redress<StyleVolumeSolid> = (solid, material) => ({ ...solid, material, swatch: redyed(solid.material, material, solid.swatch) });
  const volumeOf = (key: RepresentationKey): StyleVolume | undefined => rendition.volumes[key];
  const styledParts = (key: RepresentationKey, volume: StyleVolume): { readonly part: Part; readonly solids: readonly StyleVolumeSolid[] }[] =>
    partsAt(season, key).map(({ part, solids: own }) => ({
      part,
      solids: own.map((solid): StyleVolumeSolid => paintedAs(solid as StyleVolumeSolid, { ...solid, swatch: swatchFor(solid.material, most(volume.body.filter((other) => other.material === solid.material).map((other) => other.swatch)) ?? volume.body[0]!.swatch) })),
    }));
  const carriedAt = (key: RepresentationKey, volume: StyleVolume): ((solid: VolumeSolid) => boolean) => {
    let seasons = CARRIED.get(volume.body);
    if (seasons === undefined) CARRIED.set(volume.body, (seasons = new WeakMap()));
    let found = seasons.get(season);
    if (found === undefined) {
      const all = partsAt(season, key);
      const loose = new Set(detached(asset, volume.body, all.flatMap(({ solids }) => solids), (DEFAULT_PRINT_PROFILE.minFeatureMm * Number(key)) / 1000));
      seasons.set(season, (found = new Set(all.flatMap(({ solids }) => organsOf(solids).filter((organ) => organ.solids.every((solid) => !loose.has(solid.id))).flatMap((organ) => organ.solids.map((solid) => solid.id))))));
    }
    return (solid) => found!.has(solid.id);
  };
  const partsOf = (key: RepresentationKey, volume: StyleVolume): { readonly part: Part; readonly solids: readonly StyleVolumeSolid[] }[] => {
    const carried = carriedAt(key, volume);
    return styledParts(key, volume).map(({ part, solids }) => ({ part, solids: solids.filter(carried) }));
  };
  const strokesOf = (key: RepresentationKey, volume: StyleVolume): DrawingContext<StyleVolumeSolid>["strokes"] => (id) => {
    const strokes = strokesAt(season, key)(id);
    const carried = carriedAt(key, volume);
    const gone = season.parts.find((part) => part.id === id)?.scales[key].body.filter((solid) => !carried(solid)) ?? [];
    if (strokes === undefined || gone.length === 0) return strokes;
    const left = (view: PlanarViewpoint): Shape[] => strokes[view].filter((stroke) => !gone.some((solid) => stroke.id.startsWith(solid.id) || (solid.bone === stroke.bone && organKeyOf(solid) === organKeyOf(stroke))));
    return { elevation: left("elevation"), front: left("front"), plan: left("plan") };
  };
  const middle = (solid: VolumeSolid): readonly [number, number, number] => {
    const [mesh] = worldMeshes(asset, solid);
    return [0, 1, 2].map((d) => (mesh!.lo[d]! + mesh!.hi[d]!) / 2) as unknown as [number, number, number];
  };
  const extent = (solid: VolumeSolid): number => {
    const [mesh] = worldMeshes(asset, solid);
    return Math.max(...[0, 1, 2].map((d) => mesh!.hi[d]! - mesh!.lo[d]!));
  };
  const kinAt = (key: RepresentationKey): ((solid: StyleVolumeSolid) => Tissue | undefined) => {
    const own = asset.volumes[key];
    const claimed = new Set(season.tissues.flatMap((tissue) => tissue.materials));
    const leafy = leafyOf(asset);
    let kin: Kin[] | undefined;
    return (solid) => {
      if (own.status !== "authored" || !(claimed.has(solid.material) || leafy.has(solid.material))) return undefined;
      kin ??= own.body.map((entry) => ({ material: entry.material, bone: entry.bone, at: middle(entry), size: extent(entry), tissue: tissueOfSolid(season.tissues, entry) }));
      return kinOf(standingFor(kin, solid.material, leafy), solid, middle(solid), extent(solid));
    };
  };
  const looksAt = once((key: RepresentationKey): typeof looks => {
    const [own, volume] = [asset.volumes[key], volumeOf(key)];
    if (own.status !== "authored" || volume === undefined) return looks;
    const leafy = leafyOf(asset);
    const foliage = (solids: readonly VolumeSolid[]): number => solids.filter((solid) => leafy.has(solid.material)).length;
    const each = foliage(own.body) / Math.max(1, foliage(volume.body));
    return { ...looks, tissues: new Map(season.tissues.map((tissue) => [tissue.id, tissue.materials.every((material) => leafy.has(material)) ? standInLook(looks.tissues.get(tissue.id)!, each, organsOf(own.body.filter((solid) => tissueOfSolid(season.tissues, solid) === tissue), tissue.segmented).length) : looks.tissues.get(tissue.id)!])) };
  });
  const bodyAt = once((key: RepresentationKey): SeasonedBody<StyleVolumeSolid> => {
    const volume = volumeOf(key)!;
    const parts = partsOf(key, volume);
    return seasonBody(volume.body, parts, season.tissues, looksAt(key), quality, redress, attachedAt(asset, season, volume.body, parts, Number(key)), kinAt(key), floatingIn(asset, Number(key)));
  });
  const volumes = lazy(rendition.volumes as Record<RepresentationKey, StyleVolume>, (volume, key) => {
    const body = bodyAt(key);
    return body.changed ? { ...volume, body: body.body } : volume;
  });
  let frames: DrawingContext<StyleVolumeSolid>["frames"] | undefined;
  const representations = lazy(rendition.representations as Record<RepresentationKey, RenditionRepresentation>, (representation, key) => {
    const volume = volumeOf(key);
    if (volume === undefined) return representation;
    const painting = renditionPainting(volume.body, redyed);
    const geometry = viewsOf<RenditionRepresentation["geometry"]>(representation.geometry, (shapes, view) => {
      frames ??= Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, solved]) => [id, solved.frame]));
      return seasonShapes({ asset, denominator: representation.denominator, quality, frames, authored: volume.body, tissues: season.tissues, looks: looksAt(key).tissues, body: bodyAt(key), strokes: strokesOf(key, volume), painting, leafy: leafyOf(asset), blades: new Set(asset.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.id)) }, shapes, view) as readonly RenditionShape[];
    });
    return { ...representation, geometry };
  });
  return { ...rendition, volumes, representations };
}

/** 🎭️ A rendition in a stage and weather, on the same rig: its own solids and shapes, painted with the swatches the season names for its style. A part organ that reaches nothing of the rendition's body is left out. */
export function seasonedRendition(rendition: Rendition, asset: Asset, season: Season, state: SeasonState): Rendition {
  if (season.asset !== asset.id || rendition.asset !== asset.id) throw new Error(`season of "${season.asset}" and rendition of "${rendition.asset}" do not belong to "${asset.id}"`);
  let cache = RENDITIONS.get(rendition);
  if (cache === undefined) RENDITIONS.set(rendition, (cache = new WeakMap()));
  return cached(cache, asset, season, state, (now) => seasonRendition(rendition, asset, season, now));
}
