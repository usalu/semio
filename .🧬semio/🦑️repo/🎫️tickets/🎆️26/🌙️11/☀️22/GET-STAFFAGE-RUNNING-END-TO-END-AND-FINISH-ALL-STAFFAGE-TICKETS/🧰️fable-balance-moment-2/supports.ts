/** 🛞️ Declares contact anchors that always stand on the ground (wheels and rollers that roll while the feet plant) as supports of the structure, with the support solid the volumes of every authored scale must show for each: a low pad at the anchor on the bone of the anchor, shaped like the pads of `child-on-kick-scooter` and as thick as the smallest feature of its scale asks.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts — `volumes-structure-coverage`: exactly one support solid per support anchor and scale */
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";

const PADS: Record<string, readonly [number, number]> = { "20": [0.01, 0.006], "50": [0.01, 0.006], "100": [0.012, 0.008], "200": [0.015, 0.01], "500": [0.02, 0.015] };

/** 🧱️ Sets the supports of the structure and adds the missing support solids of `material`; `pads` gives radius and half height per scale where the smallest feature of the asset asks for more. */
export function declareSupports(asset: Asset, anchors: readonly string[], material: string, pads: Record<string, readonly [number, number]> = {}): void {
  (asset.structure as { supports: string[] }).supports = [...anchors];
  for (const [denominator, volume] of Object.entries(asset.volumes as Record<string, { status: string; structure?: Record<string, unknown>[] }>)) {
    if (volume.status !== "authored" || volume.structure === undefined) continue;
    const [radius, height] = pads[denominator] ?? PADS[denominator] ?? [0.02, 0.015];
    for (const id of anchors) {
      if (volume.structure.some((solid) => solid.part === "support" && solid.anchor === id)) continue;
      const anchor = asset.anchors.find((candidate) => candidate.id === id)!;
      volume.structure.push({ id: `support-${id}`, kind: "revolve", bone: anchor.bone, material, role: "body", tone: 0.3, profile: [[-radius, 0], [-radius, height], [radius, height], [radius, 0]], axis: [0, 0, 1], origin: [anchor.x, Number((anchor.y + height).toFixed(4)), anchor.z ?? 0], member: anchor.bone, part: "support", anchor: id });
    }
  }
}
