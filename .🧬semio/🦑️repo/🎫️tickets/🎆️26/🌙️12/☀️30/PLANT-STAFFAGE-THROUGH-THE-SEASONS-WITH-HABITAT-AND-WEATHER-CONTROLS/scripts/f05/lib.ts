/** 🧺️ What the finisher f05 adds to the kit for its row: fallen leaves in drifts, the rachis that makes a hanging cluster one organ with a firm foot, and the shoots that leave the crown.
 * @see ../kit/🟦️.ts — the kit */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, depthIn, DOWN, exit, GOLDEN, len, litter, local, mul, rnd, sub, sway, unit, type Dress, type Plant, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";

/** 🍂️ Fallen leaves as `drifts` overlapping patches about `centre` (default the foot of the crown axis) out to `radiusM`: one patch in the middle and the others on a golden spiral around it, each a {@link litter} of its own (`rings` as there), so that the leaves lie in heaps and not evenly about the trunk. Ids run `<prefix>-<drift letter>-<n>`. */
export function drifts(plant: Plant, scale: Scale, spec: Dress & { readonly radiusM: number; readonly drifts: number; readonly rings: number; readonly leafM: number; readonly widthM?: number; readonly centre?: Vec; readonly density?: number; readonly thicknessM?: number }): VolumeSolid[] {
  const centre: Vec = spec.centre ?? [plant.crown.centre[0], 0, plant.crown.centre[2]];
  return Array.from({ length: spec.drifts }, (_, k) => {
    const far = k === 0 ? 0 : spec.radiusM * (0.34 + 0.3 * rnd(`${spec.prefix}/drift/${k}/far`));
    const turn = k * GOLDEN + rnd(`${spec.prefix}/drift/${k}/turn`);
    const radiusM = spec.radiusM * (k === 0 ? 0.62 : 0.3 + 0.22 * rnd(`${spec.prefix}/drift/${k}/r`));
    return litter(plant, scale, { ...spec, prefix: `${spec.prefix}-${String.fromCharCode(97 + k)}`, centre: [centre[0] + far * Math.cos(turn), centre[1], centre[2] + far * Math.sin(turn)], radiusM, rings: spec.rings });
  }).flat();
}

/** 🪢️ Hanging clusters with their rachis: `clusters[i]` hangs at `sites[i]` (one solid a place, as the kit's `raceme`, `mass` and `pod` forms give them) and gets a slender capsule `<prefix>-<n>` from the centre line of its twig plumb down `lengthM`, numbered like its cluster. Both share the id after the first word and so are one organ, whose foot is the rachis inside the twig: scaled down to a bud it stays on its twig instead of hanging beside it. */
export function stalked(plant: Plant, sites: readonly Site[], clusters: readonly VolumeSolid[], spec: Dress & { readonly lengthM: number; readonly radiusM: number }): VolumeSolid[] {
  if (sites.length !== clusters.length) throw new Error(`stalked: ${sites.length} places for ${clusters.length} clusters`);
  return [...clusters, ...sites.map((site, i): VolumeSolid => {
    const frame = plant.frames[site.bone]!;
    const round = (p: Vec): [number, number, number] => [Math.round(p[0] * 1e4) / 1e4, Math.round(p[1] * 1e4) / 1e4, Math.round(p[2] * 1e4) / 1e4];
    return { id: `${spec.prefix}-${clusters[i]!.id.replace(/^[a-z]+-/u, "")}`, bone: site.bone, material: spec.material, role: spec.role ?? "body", tone: spec.tone, slender: true, kind: "capsule", p0: round(local(frame, site.p)), p1: round(local(frame, add(site.p, mul(DOWN, spec.lengthM)))), r0: spec.radiusM, r1: spec.radiusM * 0.7 } as VolumeSolid;
  })];
}

/** 🌿️ The shoots that leave the crown: every twig that ends inside a crown mass deeper than `from` (0 centre, 1 surface) is run on from its tip, bending from its own direction outwards from the centre of that mass and a little down, until it stands `proudM` clear of the surface; shoots longer than `mostM` are left out. Blossom and fruit that hang from such a shoot hang in front of the leaves, where the species shows them, and not inside a mass, where no view would. Each is a {@link Twig} of the next order on the bone of its twig, `radiusM` thick. */
export function emergent(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: { readonly seed: string; readonly from: number; readonly proudM: number; readonly mostM: number; readonly radiusM: number; readonly droop?: number }): Twig[] {
  const masses = plant.levels[scale].masses;
  return twigs.flatMap((twig) => {
    const tip = twig.path[twig.path.length - 1]!;
    const home = masses.map((m) => ({ m, depth: depthIn(m, tip) })).sort((a, b) => a.depth - b.depth)[0];
    if (home === undefined || home.depth < spec.from || home.depth > 1) return [];
    const on = unit(sub(tip, twig.path[Math.max(0, twig.path.length - 3)]!));
    const out = unit(add(add(mul(on, 1.1), unit(sub(tip, home.m.centre))), [0.2 * sway(`${spec.seed}/${twig.key}/x`), -(spec.droop ?? 0.2), 0.2 * sway(`${spec.seed}/${twig.key}/z`)]));
    const reach = Math.max(...masses.map((m) => (depthIn(m, tip) <= 1 ? exit(m, tip, out) : 0))) + spec.proudM * (0.7 + 0.6 * rnd(`${spec.seed}/${twig.key}/proud`));
    if (reach > spec.mostM) return [];
    const side = unit([out[2], 0, -out[0]]);
    const path: Vec[] = [tip, add(add(add(tip, mul(on, reach * 0.22)), mul(out, reach * 0.28)), mul(side, reach * 0.05 * sway(`${spec.seed}/${twig.key}/kink`))), add(add(tip, mul(on, reach * 0.1)), mul(out, reach * 0.9))];
    return [{ key: `${twig.key}/out`, bone: twig.bone, order: twig.order + 1, path, radii: [Math.min(spec.radiusM * 1.2, twig.radii[twig.radii.length - 1]!), spec.radiusM, spec.radiusM], lengthM: len(sub(path[1]!, path[0]!)) + len(sub(path[2]!, path[1]!)) }];
  });
}
