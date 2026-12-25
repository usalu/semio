// 🐄️ Example `leather-hide` — Bag and accessory parts on a hide with holes, defects and quality zones plus a rectangular remnant. The committed `🔣️.json` beside this file is the one authority both languages read.

import type { Nest2dSnapshot } from "../../🧬️schema/📸️snapshot/🟦️.ts";
import data from "./🔣️.json" with { type: "json" };

export const ID = "leather-hide";

/** 🐄️ A fresh copy of the authored problem. */
export function document(): Nest2dSnapshot {
  return structuredClone(data) as unknown as Nest2dSnapshot;
}
