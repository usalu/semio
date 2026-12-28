# 🧨️ Damaged names (U+FFFD): what the native replica still needs

The stage `damaged-names-guard-stage` guards `repo stage test|typecheck`, `repo land` and the TypeScript replica. The native (Rust) replica is unchanged: a machine that runs `repo replica run` still publishes and applies a put of a path with U+FFFD.

Rule (same as TypeScript): refuse `put` and `link`, allow `delete`. Never put it into `refuse_path` / `refusePathV1` / `shared`: those also refuse the delete, and a damaged file could never be removed.

Predicate: a Rust twin of `🚧️boundary/🧨️damaged-name/🟦️.ts` in `🚧️boundary/🛂️policy/🦀️.rs`: `pub fn damaged_name(path: &str) -> bool { path.contains('\u{fffd}') }`.

Places, relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/` (lines of the live tree on 27 December 2026):

| Direction | Place | Change |
|---|---|---|
| incoming | `🔁️replica/🔄️engine-refresh/🛬️follow/🦀️.rs:109-113` (`allowed`) | `Put` and `Link` arms: `&& !damaged_name(&path)`; `Delete` stays `true` |
| outgoing | `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs:331` (`admitted`) | `&& !damaged_name(path)` for present files; the `gone` branch (line 349) stays, so deletes are published |
| proof | `🔁️replica/🔄️engine-refresh/🧾️proof/🦀️.rs:92` (`refused`) | count a damaged `Put`/`Link` as refused, so an unapplied one is not reported as drift |

Not checked: whether `⚙️engine` has further put paths (`🌿️stage/🦀️.rs:39`, the lineage `admit` of `⚙️engine/🦀️.rs:763`) that need the same condition.

Report: like the TypeScript event `refused` with reason `damaged-name` and the text `event.damaged-name` of `🔁️replica/📖️texts/🔣️.json`.

Test to add: the vectors `🚧️boundary/🧨️damaged-name/🧪️vectors.json` against `damaged_name` in `🚧️boundary/🧪️tests/🦀️.rs`; in `🔁️replica/⚙️engine/🧪️tests/🦀️.rs` the four cases of `🔁️replica/🧪️tests/🧨️damaged-name.ts`: incoming put refused while a sound one applies, local damaged file not published while a sound one is, incoming delete not refused.
