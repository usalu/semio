/** 🌡️ The physics that follows the body of a season: region areas, leaf area index, transpiration, wind on foliage, foliage mass and the snow a plant holds. All shares are measured on the finest authored volume, so every scale has the same physics. The rig geometry, the poses' offsets and the clips' motion never change.
 * The factors for bare crowns, intercepted snow and leaf mass are authored estimates.
 *
 * @see ../../🌡️thermal/🟦️.ts — `solveThermalAt`
 */
import type { AppliedLoad, Asset, AuthoredVolume, Bone, Pose, Slug, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { qualityOf } from "../../🧊️volume/⏱️job/🟦️.ts";
import type { Appearance } from "../🎚️state/🟦️.ts";
import type { SeasonedBody } from "../🧱️body/🟦️.ts";
import { measureOf } from "../🧊️solids/🟦️.ts";

/** 🍃️ The share of the drag a crown keeps without its leaves. */
export const BARE_DRAG = 0.35;
/** ❄️ The share of the intercepted snow a crown without leaves holds. */
export const BARE_SNOW = 0.4;
/** 🌨️ The snow a full crown holds at strength 1, per square metre of crown projected on the ground, in newtons. */
export const INTERCEPTED_SNOW_PA = 100;
/** ⚖️ The fresh mass of leaf per square metre of one-sided leaf area in kilograms. */
export const LEAF_MASS_KGM2 = 0.2;
/** 🪫️ The smallest area a region keeps, as a share of its authored area: a bare region stays solvable and is shut off by its pose bindings. */
export const BARE_AREA = 0.001;

/** 📦️ What the physics of a state is measured on. */
export type PhysicsContext = {
  readonly asset: Asset;
  readonly reference: AuthoredVolume;
  readonly body: SeasonedBody;
  readonly looks: { readonly tissues: ReadonlyMap<Slug, Appearance>; readonly parts: ReadonlyMap<Slug, Appearance> };
  readonly quality: ReturnType<typeof qualityOf>;
  readonly snow: number;
};

/** 📊️ How much of each region and of the leaf surface of each bone is left, relative to the authored plant. */
export type Shares = { readonly regions: ReadonlyMap<Slug, number>; readonly bones: ReadonlyMap<Slug, { readonly own: number; readonly now: number }>; readonly leaf: { readonly own: number; readonly now: number } };

const leafy = (region: Asset["thermal"]["regions"][number]): boolean => region.model === "leaf" || region.kind === "foliage";

/** 📐️ The {@link Shares} of a seasoned reference body. */
export function sharesOf({ asset, reference, body, looks, quality }: PhysicsContext): Shares {
  const regionOf = new Map<Slug, Slug>();
  for (const entry of reference.thermal) if ("of" in entry) regionOf.set(entry.of, entry.region);
  const leafRegions = new Set(asset.thermal.regions.filter(leafy).map((region) => region.id));
  const regions = new Map<Slug, { own: number; now: number }>();
  const bones = new Map<Slug, { own: number; now: number }>();
  const leaf = { own: 0, now: 0 };
  const add = (region: Slug | undefined, bone: Slug, own: number, now: number): void => {
    if (region === undefined) return;
    const total = regions.get(region) ?? { own: 0, now: 0 };
    regions.set(region, { own: total.own + own, now: total.now + now });
    if (!leafRegions.has(region)) return;
    const at = bones.get(bone) ?? { own: 0, now: 0 };
    bones.set(bone, { own: at.own + own, now: at.now + now });
    leaf.own += own;
    leaf.now += now;
  };
  for (const solid of reference.body) {
    const region = regionOf.get(solid.id);
    if (region === undefined) continue;
    const { area } = measureOf(solid, quality);
    const tissue = body.tissueOf.get(solid.id);
    const look = tissue === undefined ? undefined : looks.tissues.get(tissue.id)!;
    add(region, solid.bone, area, body.removed.has(solid.id) ? 0 : area * (look === undefined ? 1 : look.size * look.size * look.girth));
  }
  for (const { part, solid } of body.added) add(part.region, solid.bone, 0, measureOf(solid, quality).area);
  return { regions: new Map([...regions].map(([id, { own, now }]) => [id, own > 0 ? now / own : 1])), bones, leaf };
}

/** 🌲️ The leaf share of every bone and its subtree; `null` for a subtree that carries no leaf in the authored plant. */
function subtreeShares(asset: Asset, shares: Shares): ReadonlyMap<Slug, number | null> {
  const totals = new Map<Slug, { own: number; now: number }>(asset.rig.bones.map((bone) => [bone.id, { ...(shares.bones.get(bone.id) ?? { own: 0, now: 0 }) }]));
  const parent = new Map(asset.rig.bones.map((bone) => [bone.id, bone.parent]));
  for (const [id, own] of shares.bones)
    for (let at = parent.get(id); at !== null && at !== undefined; at = parent.get(at)) {
      const total = totals.get(at)!;
      total.own += own.own;
      total.now += own.now;
    }
  return new Map([...totals].map(([id, { own, now }]) => [id, own > 0 ? Math.min(1, now / own) : null]));
}

/** 🍎️ The share that is left, for every bone and its subtree, of the solids of tissues that are no foliage (fruit, blossom): what carried and imposed loads hang on. `null` where there is none. */
function fruitShares({ asset, reference, body, looks, quality }: PhysicsContext, shares: Shares): ReadonlyMap<Slug, number | null> {
  const leafRegions = new Set(asset.thermal.regions.filter(leafy).map((region) => region.id));
  const foliage = new Set(reference.thermal.flatMap((entry) => ("of" in entry && leafRegions.has(entry.region) && shares.bones.size > 0 ? [entry.of] : [])));
  const own = new Map<Slug, { own: number; now: number }>();
  for (const solid of reference.body) {
    const tissue = body.tissueOf.get(solid.id);
    if (tissue === undefined || foliage.has(solid.id)) continue;
    const { area } = measureOf(solid, quality);
    const at = own.get(solid.bone) ?? { own: 0, now: 0 };
    own.set(solid.bone, { own: at.own + area, now: at.now + (body.removed.has(solid.id) ? 0 : area * looks.tissues.get(tissue.id)!.size ** 2) });
  }
  return subtreeShares(asset, { ...shares, bones: own });
}

/** 🧊️ The snow loads of a state: the intercepted snow of the whole crown, hung on the bones in proportion to the surface they carry. */
function snowLoads({ asset, reference, body, quality, snow }: PhysicsContext, shares: Shares): AppliedLoad[] {
  if (snow <= 0) return [];
  const surface = new Map<Slug, number>();
  for (const solid of reference.body) if (!body.removed.has(solid.id)) surface.set(solid.bone, (surface.get(solid.bone) ?? 0) + measureOf(solid, quality).area);
  for (const { solid } of body.added) surface.set(solid.bone, (surface.get(solid.bone) ?? 0) + measureOf(solid, quality).area);
  const total = [...surface.values()].reduce((sum, area) => sum + area, 0);
  if (!(total > 0)) return [];
  const crown = (Math.PI / 4) * asset.dimensions.widthM * asset.dimensions.depthM;
  const held = BARE_SNOW + (1 - BARE_SNOW) * (shares.leaf.own > 0 ? Math.min(1, shares.leaf.now / shares.leaf.own) : 0);
  const newtons = snow * INTERCEPTED_SNOW_PA * crown * held;
  const length = new Map(asset.rig.bones.map((bone) => [bone.id, bone.lengthM]));
  return [...surface].map(([bone, area]) => ({
    id: `season-snow-${bone}`.slice(0, 64),
    kind: "snow" as const,
    title: { en: "Snow held by the plant", de: "Vom Gewächs gehaltener Schnee" },
    bone,
    x: length.get(bone)! / 2,
    y: 0,
    fxN: 0,
    fyN: -(newtons * area) / total,
    source: "authored-estimate" as const,
  }));
}

/** 🦴️ The rig with the mass of the foliage that is left and of the parts that came: offsets, lengths and joints are the authored ones. */
function loaded({ asset, body, looks }: PhysicsContext, shares: Shares): Asset["rig"] {
  const extra = new Map<Slug, number>();
  const leafKg = LEAF_MASS_KGM2 * asset.thermal.regions.filter(leafy).reduce((sum, region) => sum + region.areaM2, 0);
  if (shares.leaf.own > 0)
    for (const [bone, { own, now }] of shares.bones) if (own > 0 && now < own) extra.set(bone, ((now - own) / shares.leaf.own) * leafKg);
  const parts = new Map<Slug, { massKg: number; bones: Slug[] }>();
  for (const { part, solid } of body.added) {
    const entry = parts.get(part.id);
    if (entry === undefined) parts.set(part.id, { massKg: part.massKg * looks.parts.get(part.id)!.share * looks.parts.get(part.id)!.size ** 3, bones: [solid.bone] });
    else entry.bones.push(solid.bone);
  }
  for (const { massKg, bones } of parts.values()) for (const bone of bones) extra.set(bone, (extra.get(bone) ?? 0) + massKg / bones.length);
  if (extra.size === 0) return asset.rig;
  const heavier = (bone: Bone): Bone => {
    const change = extra.get(bone.id);
    return change === undefined || bone.mass === undefined ? bone : { ...bone, mass: { ...bone.mass, kg: Math.max(bone.mass.kg / 2, bone.mass.kg + change) } };
  };
  return { ...asset.rig, bones: asset.rig.bones.map(heavier) };
}

/** 🔁️ The parts of an asset whose physics a state changes; everything else is the asset's own. */
export function seasonPhysics(context: PhysicsContext): Pick<Asset, "rig" | "thermal" | "poses" | "clips"> {
  const { asset } = context;
  const shares = sharesOf(context);
  const share = (region: Slug): number => shares.regions.get(region) ?? 1;
  const bare = new Set(asset.thermal.regions.filter((region) => share(region.id) === 0).map((region) => region.id));
  const changed = asset.thermal.regions.some((region) => share(region.id) !== 1);
  const thermal: Asset["thermal"] = changed
    ? {
        ...asset.thermal,
        regions: asset.thermal.regions.map((region) => {
          const f = Math.max(share(region.id), BARE_AREA);
          return share(region.id) === 1 ? region : { ...region, areaM2: region.areaM2 * f, ...(region.leaf === undefined ? {} : { leaf: { ...region.leaf, leafAreaIndex: region.leaf.leafAreaIndex * f } }) };
        }),
      }
    : asset.thermal;
  const emitters = new Map(asset.thermal.emitters.flatMap((emitter) => (emitter.kind === "transpiration" && emitter.region !== undefined && share(emitter.region) < 1 ? [[emitter.id, share(emitter.region)] as const] : [])));
  const drag = subtreeShares(asset, shares);
  const boneOfAnchor = new Map(asset.anchors.map((anchor) => [anchor.id, anchor.bone]));
  const windFactor = (load: AppliedLoad): number => {
    const bone = load.bone ?? load.distributed?.bone ?? (load.anchor === undefined ? undefined : boneOfAnchor.get(load.anchor));
    const left = bone === undefined ? null : drag.get(bone);
    return left === null || left === undefined ? 1 : BARE_DRAG + (1 - BARE_DRAG) * left;
  };
  const borne = fruitShares(context, shares);
  const dragged = (load: AppliedLoad): AppliedLoad => {
    const at = load.bone ?? load.distributed?.bone ?? (load.anchor === undefined ? undefined : boneOfAnchor.get(load.anchor));
    const k = load.kind === "wind" ? windFactor(load) : load.kind === "carried" || load.kind === "imposed" ? ((at === undefined ? null : borne.get(at)) ?? 1) : 1;
    if (k === 1) return load;
    const d = load.distributed;
    return { ...load, fxN: load.fxN * k, fyN: load.fyN * k, ...(load.fzN === undefined ? {} : { fzN: load.fzN * k }), ...(d === undefined ? {} : { distributed: { ...d, wxNPerM: d.wxNPerM * k, wyNPerM: d.wyNPerM * k, ...(d.wzNPerM === undefined ? {} : { wzNPerM: d.wzNPerM * k }) } }) };
  };
  const snow = snowLoads(context, shares);
  const poses: Pose[] = asset.poses.map((pose) => {
    const loads = pose.loads.map(dragged);
    const added = snow.length === 0 || pose.loads.some((load) => load.kind === "snow") ? [] : snow;
    const regions = Object.fromEntries(Object.entries(pose.thermal.regions).map(([id, binding]) => [id, bare.has(id) ? { ...binding, exposedFraction: 0, sunlitFraction: 0 } : binding]));
    const strengths = Object.fromEntries(Object.entries(pose.thermal.emitters).map(([id, value]) => [id, value * (emitters.get(id) ?? 1)]));
    return { ...pose, loads: [...loads, ...added], thermal: { ...pose.thermal, regions, emitters: strengths } };
  });
  const clips = asset.clips.map((clip) => {
    const tracks = clip.tracks.map((track) => {
      const [kind, id, field] = track.target.split(":");
      const k = kind === "emitter" ? (emitters.get(id!) ?? 1) : kind === "region" && bare.has(id!) && (field === "exposedFraction" || field === "sunlitFraction") ? 0 : 1;
      return k === 1 ? track : { ...track, keys: track.keys.map((key) => ({ ...key, v: key.v * k })) };
    });
    return tracks.every((track, i) => track === clip.tracks[i]) ? clip : { ...clip, tracks };
  });
  return { rig: loaded(context, shares), thermal, poses, clips };
}
