not ready: no stage; investigation shows neither reason is a live bug (unmapped-path is stale, not-portable is legitimate refusal), the misleading part is the lifetime counter, whose fix needs a TS+Rust parity change that cargo cannot prove now

# OF1: offload fallbacks unmapped-path 3566 and not-portable 2054

## Dedupe
RX3/FX2/TH3 (coordination.md) cover memory-need admission, stale launcher/cool-down, and the gate fleet circuit; none touches path mapping or portability classification. TH3/OF2 own infrastructure, pin-failed, no-idle-machine.

## Source of the two reasons
- `unmapped-path` and `not-portable` are produced in `🚀️offload/🗺️paths/🟦️.ts` (planOffloadV1/scan, rustc units) and `🏗️buildscript/☁️offload/🟦️.ts` (build scripts, always `not-portable` with detail `build-script: <why>`).
- Counters are one file per reason under `.cache/f/offload-counters/reason/`, size = lifetime count since 2026-11-14, never reset. The per-event detail is in `.cache/b/r/m/u/x/offload.jsonl` (kind, reason, detail, crate, atMs).

## Reading of the status numbers (the core finding)
1. `offload.local` / `offload.fleet` in `repo fleet status` are the compile slots held right now (reader counts `light-N.lock` holders), not remote runs. "0 remote runs" is a misreading. `out` = 9958 lifetime units handed to workers; the log shows 4841 `offload-run` records, 11/30: ~1200 runs on 4 origins, 12/06: 28.
2. Every reason counter is cumulative. mtime of the files shows `unmapped-path` last incremented 12/03 07:42 (so 3566 is history, nothing since), `not-portable` last 12/07 13:38.

## unmapped-path: fixed history, no live source
Log detail (136 records, last 12/03 07:42, none after): 117x "no --remap-path-prefix covers the module directory /Users/ueli/Documents/semio", 10x "source outside CARGO_MANIFEST_DIR", 5x "dependency <path>", 4x proc-macro source authority. The module-directory case (11/28 49, 11/30 56, 12/03 3) was the missing remap of the workspace root; it stopped on 12/03 and the current code (paths 🟦️.ts lines 325/326) only fires when a unit really lacks a remap. Not a bug now.

## not-portable: legitimate refusals, by cause (log 11/22-12/06, 1194 records)
- 680 `build-script: spawns-process`: build scripts of serde, serde_core, zmij, quote, proc-macro2, libc, anyhow, thiserror, crc32fast, ... that run `Command::new(rustc) --version`. Declared non-hermetic by policy (`sourceMarkers`), each costs ~100 ms locally and its result is shared through the unit cache key, so offloading gains nothing.
- 74 `host-probing` (cc/pkg-config/bindgen markers), 57+43 `DEP_*`/`CARGO_MANIFEST_LINKS` env (prettyplease via wit-bindgen-rust), 38 undeclared env (ICU4X_DATA_DIR, ENSURE_NO_PANIC), 10 `reads-outside-manifest` (our own repo-cli/mcp/launcher build scripts read workspace schemas, correct), 3 `source` (capacity-schema).
- 282 `the mutation derive ... reads workspace files that no compile of this unit has recorded yet`: designed one-time first local compile, then the unit offloads (last 12/05).
No misclassified rustc unit was found; no portable unit is held back by these two reasons.

## Where throughput really went
Daily offload-run: 11/30 ~1250, 12/02 ~300, 12/03 ~94, 12/04 ~117, 12/05 2, 12/06 28, while `offload-local-fallback:infrastructure` grew 85 -> 222 (12/04) -> 173/day. The collapse of remote runs is infrastructure (OF2), not path mapping.

## Not built, follow-up
OF1-F1 (status honesty): add per-reason last-seen time (mtime of the reason file) to the fact/section `offload` (`reasonsLastAtMs`) and print "(last 4 d ago)" for reasons idle > 24 h, so stale lifetime counters stop reading as live blockers. Needs the same change in TS (fleet-status 🟦️.ts, readers, counters, 3 schema definitions, Messages + 🗜️runtime regenerated) and Rust (readers/🚀️offload, aggregate, render, summary + 🐍️.py oracle). Not staged: the Rust half cannot be proven while the cargo proof lane is blocked (GP1a path escape), and a TS-only half would break the TS/Rust parity law.
OF1-F2 (optional): decline probe-only build scripts as `cheap` rather than `not-portable` so the counter reflects cost.
