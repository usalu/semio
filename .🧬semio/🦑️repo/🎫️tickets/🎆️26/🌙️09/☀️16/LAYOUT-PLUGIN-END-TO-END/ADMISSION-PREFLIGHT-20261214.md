# Admission preflight, 2026-12-14

Script: `admission-preflight.ts` in this ticket folder. Run it with bun and these env vars: `ROOT`, `SRC`, `MODS`, `LOCK`, `POLICY`, `OUT`. Optional vars: `NAMES` (comma-separated crate names), `ALLFEAT=1`.

It calls the real `readRustSourceClosureV1`, `rustSourceCountsV1` and `cargoSourceBoundaryExcessV1`, plus the `limitsReadCrateV1` / `limitsCfgSetsV1` helpers of `repo limits`.

## Rules found (`🎟️admission/🟦️.ts` and `📥️source/🟦️.ts`)

- Admission runs per compilation unit (lib, proc-macro, bin, custom-build, test). It only checks units with `provenance.kind=workspace`, i.e. path crates.
- The closure of a unit starts at the unit's entry file. It follows `mod x;` (`x.rs` or `x/mod.rs`) and `#[path]` mounts, cfg-selected with the real `rustc --print cfg` plus the unit's features.
- `include!` files are source and count toward files, bytes and lines. `include_str!` and `include_bytes!` files (JSON fixtures) are embedded data. They count toward neither files nor bytes. They have a separate ceiling of 256 files and 16 MiB.
- Counts, from `rustSourceCountsV1`:
  - `files` is the number of distinct authored `.rs` files, plus compiler-generated files owned by a build script.
  - `bytes` is the raw byte size of those files.
  - `lines` is the sum of `activeLines`. After cfg selection, `#[cfg(test)]` items are removed unless the unit is a test unit. The count is `selected.split("\n").length`.
- Breach condition: `files > maxFiles || bytes > maxBytes`, reported as `process.source.boundary-exceeded`. Lines over the cap give `process.source.active-lines-exceeded`.
- Caps are `min(limit, crate-own-metadata)`:
  - `limit` is the matching `unitLimits` row of the caching policy `⚡️caching/🔣️policy.json`, if one exists, else the default 262144 bytes / 32 files / 4000 lines. A row matches on manifest, packageName, target and kind (`library`, `test`, ...).
  - The crate's own `[package.metadata.semio.rust-source-boundary]` can only tighten the cap, because it is min'd, never raise it.
  - Only `unitLimits` raise it. That is why `semio-framework-repo-cli` passes: its library has 3145728 bytes / 212 files / 18500 lines. My estimator replica gives 73 files, 882896 bytes, 12887 lines against those caps.
- No crates are exempt. Only `unitLimits` rows give more room.
- Test units use cfg `test` and a different `unitLimits` row. The dev-server graph evidently contains no test units. Many lib-test closures exceed the caps, yet those crates were admitted in the log (for example `semio-framework-value-factory` lib-test at 290072 bytes, `semio-framework-value-retained-clone` at 33 files). So tests are not admitted for this build.

## Validation of the replica

- `semio-plugin-decl-app` lib: 31 files, 327108 bytes, 4389 lines. The log's breach was at 30 files and 323508 bytes, which is where the read crossed the cap. The crate is mid-split, so the exact bytes drift. Consistent.
- `semio-framework-repo-cli` lib: 882896 bytes against 3145728 caps. It passes.
- `semio-framework-pixels-vp8l` has been split since the breach and is now small (22217 bytes for the lib). This is not directly comparable.
- No crate in the first 603 units of the log (the ones admitted) breaches in my replica for non-test kinds.
- Of the 1142 path packages in the Layout `Cargo.lock`, 1142 were evaluated, none missing. Each was evaluated with default features for lib, bin and build entries, under host and wasm32 cfg sets.

## Result: crates that real admission would refuse today (excluding `semio-plugin-decl-app`)

| crate | manifest | files | bytes | lines | caps |
|---|---|---|---|---|---|
| `semio-os-flow-host-session` | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/Cargo.toml` | 21 | 263472 | 2945 | 32 / 262144 / 4000 |

Only bytes breach, by 1328 bytes (100.5%).

Feature-gated note: `semio-plugin-guest-contract` reaches 263063 bytes only with all features. The extra feature is `original-actor-context-testing`, which nothing in a Cargo.toml enables outside its own dev-dependencies. With default features it is 88.5%, so it is fine.

## Within 5% of a cap (95% to 100%), non-test units, default features, host

None of these is in the first 603 admitted units. Items below 95% are not listed.

| crate | files | bytes | lines | tightest |
|---|---|---|---|---|
| `semio-s-artifact-stdio-pdf-native-save` | 18 | 209401 | 3992 | lines 99.8% |
| `semio-s-artifact-stdio-xlsx-base-vocabulary` | 23 | 205718 | 3991 | lines 99.8% |
| `semio-framework-replication-history` (already admitted) | 15 | 259951 | 2570 | bytes 99.2% |
| `semio-s-artifact-stdio-xlsx-base-worksheet-foundation` | 19 | 249894 | 3966 | lines 99.2% |
| `semio-s-artifact-draw-drawing-editor` | 14 | 259644 | 3397 | bytes 99.0% |
| `semio-s-artifact-stdio-xlsx-base-worksheet-edit` | 13 | 258556 | 2230 | bytes 98.6% |
| `semio-plugin-reactor-turn` | 19 | 255981 | 3057 | bytes 97.6% |
| `semio-plugin-decl-views` | 27 | 255188 | 3251 | bytes 97.3% |
| `semio-framework-pixels-codecs` | 20 | 253883 | 3138 | bytes 96.8% |
| `semio-plugin-window-config` | 14 | 252907 | 2137 | bytes 96.5% |
| `semio-plugin-decl-surface` | 10 | 252130 | 3508 | bytes 96.2% |
| `semio-framework-3d-brep-intersect` | 16 | 186587 | 3839 | lines 96.0% |
| `semio-ui-contract-values` | 21 | 251294 | 3699 | bytes 95.9% |
| `semio-os-flow-host-core` | 26 | 236828 | 3815 | lines 95.4% |
| `semio-s-artifact-layout-layout-diff` | 24 | 249519 | 2885 | bytes 95.2% |

`semio-s-artifact-stdio-pdf-native-save`, `-xlsx-base-vocabulary` and `-xlsx-base-worksheet-foundation` are wasm-neutral. Their counts do not change under wasm32 cfg.

## Caveats

- Cfg sets are the repo's `limitsCfgSetsV1` approximation of `rustc --print cfg` for host and wasm32.
- Features are each crate's default features. Counts under all features differ for a few crates (see `semio-plugin-guest-contract` above). No other crate reaches 100% with all features.
- The Layout `Cargo.lock` path packages (1142) are a superset of the 1031 admitted workspace units.
- The `playground:components` graph's manifest was not named in the log. I assumed the Layout workspace.
- Test targets are excluded from the verdict, as argued above. They are listed in `🗑️generated/preflight-rows.json` (lib-test, test).
