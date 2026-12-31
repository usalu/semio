// 🛤️ A bent rail plan, shared with the Rust example through the committed JSON.
import type { Nest2dSnapshot } from "../../🧬️schema/📸️snapshot/🟦️.ts";
import data from "./🔣️.json" with { type: "json" };
export const ID = "curved-rails";
/** 🛤️ A fresh copy of the authored Curve problem. */
export function document(): Nest2dSnapshot { return structuredClone(data) as unknown as Nest2dSnapshot; }
