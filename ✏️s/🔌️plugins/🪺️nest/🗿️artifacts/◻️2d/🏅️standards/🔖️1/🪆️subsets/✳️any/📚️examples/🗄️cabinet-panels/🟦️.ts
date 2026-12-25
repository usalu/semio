// 🗄️ Example `cabinet-panels` — Grained kitchen cabinet panels on guillotine-cut boards, with a reusable offcut. The committed `🔣️.json` beside this file is the one authority both languages read.

import type { Nest2dSnapshot } from "../../🧬️schema/📸️snapshot/🟦️.ts";
import data from "./🔣️.json" with { type: "json" };

export const ID = "cabinet-panels";

/** 🗄️ A fresh copy of the authored problem. */
export function document(): Nest2dSnapshot {
  return structuredClone(data) as unknown as Nest2dSnapshot;
}
