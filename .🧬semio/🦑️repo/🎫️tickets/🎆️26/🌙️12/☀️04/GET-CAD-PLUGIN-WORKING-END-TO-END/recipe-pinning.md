# Stale rustc wrapper pinned after re-sealing

Finding: the target recipe key is not the defect. `cargoTargetRecipeCanonicalV1` hashes the sorted `environment`, which holds `RUSTC_WRAPPER=…/rustc-wrapper-<seal digest>`, so a different seal digest already yields a different recipe key (recipe dir `t/<key>/recipe.json`). The stale `recipe.json` I moved (03:21, wrapper `15b9ee53c581ff14`) was only the symptom.

Root cause: `sealUnleasedV1` falls back to `lastGoodV1` whenever the live tooling does not parse, load or settle (a peer is mid-edit). That fallback had no age bound and `touch(directory)` refreshed the snapshot mtime on every use, so a 03:02 seal (texts catalog 19 KB, without `cargo.the-broker-closed-the-connection-before-it`) kept being served at 04:16. The wrapper and recipe were derived from it, and the build crashed rendering the missing key.

Fix (schema-first): `🧬️schema/🔣️.json` seal policy gains `lastGoodMaximumMilliseconds` (600000). `lastGoodV1` refuses a snapshot whose marker (`sealed.json`, never touched by use) is older, so the seal throws `cargo.no-sealed-snapshot-of-the-tooling-could` naming the blocking place instead of silently pinning old tooling.

Test: `🏛️seal/🧪️tests/🟦️.ts` "a last good snapshot older than the bound is refused…" (fresh fallback serves, over-bound throws). Verdict pending the run after bootstrap4.

## Update after bootstrap4 (still pinned to 15b9)

bootstrap4 (recipe moved aside, fresh recipe) still used `rustc-wrapper-15b9ee53c581ff14`, although sealing the live tooling now succeeds (a scratch seal gives `335920e7cb57d0d6`, fresh, nothing blocked). So the pin does not come from the seal fallback alone.

A resident process holds the stale seal: PID 32965, started 03:02:25, parent 1, running `sealed/15b9ee53c581ff14/…/unit-cache/📜️script.ts --semio-unit-cache gc --single-flight --watch --root …/.cache/b/r/m/u`. It runs the old code and old texts catalog and the clients keep taking its seal and wrapper. It is not mine, so it is not killed here; retiring it (or having clients compare their own seal digest with the broker's and refuse a mismatch) is the fleet-level fix.

## Fleet fix (superseded seal)

`supersedingSealV1(root, own)` in `🏛️seal/🟦️.ts` answers the digest of a newer sealed snapshot with the same entries (judged by the never-touched markers). `watchUnitCachePressureV1` takes `superseded` and ends with reason `superseded` at the start of a round; `--semio-unit-cache gc --watch` passes it from its own `sealed/<digest>` directory, so a watcher on old tooling retires itself and the next build starts one on the current seal. Tests: seal "a snapshot is superseded…", gc "ends as soon as its sealed snapshot is superseded…". A client-side digest handshake with the broker is not implemented: the broker socket protocol carries no digest.
