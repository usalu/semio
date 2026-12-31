/** 🌳️ The wood of the small-leaved lime: its straight stem and limbs drawn as stout stem and arching limbs, for the asset (`../r8/lime-asset.ts`) and the seasons (`./small-leaved-lime.ts`) alike. */
import { gnarled } from "../q2/lib.ts";
import { arched, straightened } from "../r2/lib.ts";
import { readTubes } from "./lib.ts";

export const authored = readTubes("small-leaved-lime");

export const COMBS = ["w", "e", "n", "s", "a", "b"].flatMap((side) => [1, 2, 3, 4, 5].flatMap((t) => [1, 2, 3].map((k) => `${side}${t}-b${k}-t`)));
export const combed = (w: { readonly id: string }): boolean => COMBS.some((prefix) => w.id.startsWith(prefix));
/** 🌳️ The stem pieces, then the limb that leaves a piece, its outer stretch, its branches. */
const STEM: Readonly<Record<string, number>> = { "root-plate": 0, trunk: 1, ld1: 2, ld2: 3, ld3: 4, ld4: 5, "fol-top": 6 };
const parentOf = new Map(authored.asset.rig.bones.map((bone) => [bone.id, bone.parent as string | null]));
const boneRank = (bone: string): number => STEM[bone] ?? (bone.endsWith("-collar") ? boneRank(parentOf.get(bone)!) : boneRank(parentOf.get(bone)!) + 1);
const rank = (w: { readonly id: string; readonly bone: string }): number => boneRank(w.bone) + (/-b\d+/u.test(w.id) ? 1 : 0);
const own = (w: { readonly id: string }): boolean => !w.id.startsWith("root") && !w.id.includes("epi") && !combed(w);
const onStem = (w: { readonly bone: string }): boolean => w.bone in STEM;
export const limbs = gnarled(arched(straightened(authored, (w) => own(w) && onStem(w)), rank, (w) => (!own(w) || onStem(w) ? 0 : /-b\d+/u.test(w.id) ? 0.06 : /^l.\d/u.test(w.id) ? 0.13 : 0.05)), { material: "lime-bark", tone: 0.4, prefix: "limb" }, {
  seed: "tilia",
  pick: own,
  drop: (w) => w.id.endsWith("-collar"),
  orderOf: rank,
  plain: (w) => w.id === "trunk",
  hostOf: (w) => (w.id !== w.bone ? w.bone : onStem(w) ? undefined : parentOf.get(w.bone)!.endsWith("-collar") ? parentOf.get(parentOf.get(w.bone)!)! : parentOf.get(w.bone)!),
  stout: (w, y) => (onStem(w) ? 1.3 + 0.6 * Math.min(1, y / 9) : 1.45),
  kinkOf: (w) => (w.id === "trunk" ? 0 : 1),
  pointed: (w) => /-b\d+/u.test(w.id) || w.id.startsWith("fol-"),
  bowOf: (w) => (w.id === "trunk" ? 0.2 : onStem(w) ? 0.8 : 1),
  bend: { 50: { everyM: 0.8, kinkM: 0.07, bowM: 0.35 }, 100: { everyM: 0.8, kinkM: 0.07, bowM: 0.35 }, 200: { everyM: 1, kinkM: 0.07, bowM: 0.35 }, 500: { everyM: 1.4, kinkM: 0.07, bowM: 0.35 } },
  stoutM: 0.12,
});
