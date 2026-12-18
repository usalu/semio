/** 🏷️ The two small keys the client needs before any quiz material: the public tag of a learner and the key of a value in crowd counts. They stand apart from the views so that a client that shows the course lazily does not carry the sheets with them.
 *
 * @see ../👁️views/🟦️.ts — the views that name them
 * @see ../👁️views/🦀️.rs — `learner_tag`, `value_key`
 */
import { fnv1a32 } from "../🎲️randomness/🟦️.ts";

/** 🏷️ The public, non-reversible tag of a learner: FNV-1a of the id as 8 lowercase hex digits; a client finds its own leaderboard row by computing it from its own id. */
export function learnerTag(learner: string): string {
  return fnv1a32(learner).toString(16).padStart(8, "0");
}

/** 🔣️ The key of a value in crowd counts: its ECMAScript `Number::toString` text, the shortest round-trip JSON number (`0.12`, `250`, `1e+21`, `1e-7`; `-0` → `0`) — Rust `value_key`. */
export function valueKey(value: number): string {
  return String(value);
}
