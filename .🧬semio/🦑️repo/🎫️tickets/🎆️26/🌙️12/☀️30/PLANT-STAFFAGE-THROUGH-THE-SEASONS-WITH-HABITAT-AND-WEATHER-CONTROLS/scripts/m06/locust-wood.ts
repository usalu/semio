/** 🌳️ The wood of the black locust: its straight stem and limbs drawn as crooked ones, for the asset (`../r9b/locust-asset.ts`) and the seasons (`./black-locust.ts`) alike. */
import { readPlant } from "../kit/🟦️.ts";
import { gnarled } from "../q2/lib.ts";

export const authored = readPlant("black-locust", { foliage: ["locust-leaf-sun", "locust-leaf-shade"] });
const STEM: Readonly<Record<string, number>> = { trunk: 1, ld1: 2, ld2: 3, ld3: 4, "fol-top": 5 };
const parentOf = new Map(authored.asset.rig.bones.map((bone) => [bone.id, bone.parent as string | null]));
/** 🪜️ The axis an axis grows out of: the limb piece for a side branch, the piece before it for the rest. */
const hostOf = (w: { readonly id: string }): string | undefined => { const side = /^side-(l\d+-[ab])/u.exec(w.id); return side !== null ? side[1] : w.id === "trunk" ? undefined : (parentOf.get(w.id) ?? undefined); };
const orderOf = (w: { readonly id: string }): number => { const host = hostOf(w); return STEM[w.id] ?? (host === undefined ? 1 : orderOf({ id: host }) + 1); };
export const limbs = gnarled(authored, { material: "locust-bark", tone: 0.36, prefix: "limb" }, {
  seed: "robinia-limb",
  pick: (w) => !w.id.startsWith("root"),
  orderOf,
  hostOf,
  stout: (w, y) => (w.id in STEM ? 1.2 + 0.25 * Math.min(1, y / 12) : 1.3),
  kinkOf: (w) => (w.id === "trunk" ? 0.25 : w.id in STEM ? 1.2 : 1),
  bowOf: (w) => (w.id === "trunk" ? 0.3 : 1),
  pointed: (w) => w.id.startsWith("side-") || w.id.startsWith("fol-"),
  bend: { 50: { everyM: 1.05, kinkM: 0.16, bowM: 0.38 }, 100: { everyM: 1.05, kinkM: 0.16, bowM: 0.38 }, 200: { everyM: 1.2, kinkM: 0.2, bowM: 0.34 }, 500: { everyM: 1.6, kinkM: 0.22, bowM: 0.34 } },
  stoutM: 0.14,
});
