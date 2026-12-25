// 👕️ Example `sweatshirt-marker` — Curved garment pieces on a fleece strip with half-turn nap rotation and mirrored pairs. The committed `🔣️.json` beside this file is the one authority both languages read.

import type { Nest2dSnapshot } from "../../🧬️schema/📸️snapshot/🟦️.ts";
import data from "./🔣️.json" with { type: "json" };

export const ID = "sweatshirt-marker";

/** 👕️ A fresh copy of the authored problem. */
export function document(): Nest2dSnapshot {
  return structuredClone(data) as unknown as Nest2dSnapshot;
}
