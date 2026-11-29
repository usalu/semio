# 🔥 Heavy BIM Model Units (read-only audit)

Scope: five library units that the last build flagged as over the 1536 MB per-unit rustc ceiling. Read-only: no source edits, no cargo, no modifying git. Method: manifest parse, `#[path]`/`mod` graph walk from each `[lib]` root (approximate: inline `#[path = "."]` modules handled, `cfg(test)` mounts tracked separately), keyword counts, and peak evidence from `.cache/b/r/m/u/c/*.peak`.

Workspace root: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`. Source paths below are relative to `🏅️standards/🔖️1/🪆️subsets/✳️any/`.

## Ranked summary

Ranked by most recent recorded peak (`.peak` mtime). Peak values are the raw numbers in the `.peak` files; their unit is not stated in the file, and they are read here as MB.

| Rank | Crate | Lib bytes (files) | cfg(test) bytes | Deps | Recorded peak (latest) | Main driver | Proposed split |
|---|---|---|---|---|---|---|---|
| 1 | `semio-s-artifact-bim-model-modify` | 175,787 (18) | 23,062 | 57 | 4622 MB (ffb0, 11-28 18:39); 732 (d2da) | `io/export/*` mounted into the mutation crate (energy/build 27.7 KB, ifc/data 22.5 KB, ifc/frame 12.2 KB) plus 6 mutation sub-folders; 203 match arms, 7 generic fns | Move `io/export/*` out, one crate per export format; split `map`, `copies`, `cut` into their own crates |
| 2 | `semio-s-artifact-bim-model-window-world` | 25,089 (3) | 9,945 | 60 | 4420 MB (cdff, 11-28 19:14); 847 (cfde) | Small source (35 KB) but 60 deps and a heavy upstream graph; `envelope` (9.3 KB) and `config` sit inside the crate | Carve `envelope`, `config`, `actions`, `presence` into crates; leave `utilities` out |
| 3 | `semio-s-artifact-bim-model-window-plan` | 14,163 (3) | 1,885 | 60 | 3128 MB (cdff, 11-28 19:16); 1198 (cfde) | Smallest source of the five, yet 60 deps; same 60-dep fan-out as world, so the peak is dependency-driven, not source-driven | Carve `config` (1.3 KB + tests) into `window-plan-config`; trim the manifest to actually used deps |
| 4 | `semio-s-artifact-bim-model-components` | 185,859 (18) | 20,167 | 49 | 2703 MB (ffb0, 11-28 18:16); 1020 (9c33) | `diagnostics` tree: `messages` 30 KB, `diagnostics/` 22.6 KB, `references` 21.7 KB, `validity` 19.1 KB; 249 match arms; 21 const/static items | Carve `diagnostics/*` (messages, references, validity) into `components-diagnostics-*` crates; keep `components` as the facade |
| 5 | `semio-s-artifact-bim-model-bim` | 215,472 (19) | 12,853 | 61 | 2298 MB (d2da, 11-28 19:20); 1852 (9c33); the build log reports 2886 MB | `play-app` 28.7 KB, lib root 25.1 KB, `fixture` 25.1 KB, command modules (export-model 22.9 KB, export-sheets 15.7 KB, export-schedule-csv 15.1 KB); 493 match arms; 46 const/static items; `include_*` of a 14 KB JSON fixture under `tests/fixtures` | Move `commands/export-*` into one crate each; move `play-app` and `fixture` out of the lib |

Bim `include_*` targets are fixture JSON, not generated tables. Modify has one `include_str!` of a 189-byte grammar file, negligible.

## 1. `semio-s-artifact-bim-model-modify`

- Manifest: `🧬️schema/🧬️mutations/🧙️modify/📦️packages/🦀️rust/Cargo.toml`, lib `🦀️.rs` in that package dir. Source root: `🧬️schema/🧬️mutations/🧙️modify/🦀️.rs` (4.7 KB root file).
- Measured: 22 files, 198,849 bytes total. Lib target 18 files, 175,787 bytes. Test-only (`cfg(test)`) 4 files, 23,062 bytes.
- Largest: `io/export/energy/build` 27,755 B; `io/export/ifc/data` 22,458 B; `mutations/modify/map` 19,544 B; `copies` 16,966 B; `io/export/ifc/frame` 12,232 B; `cut` 12,226 B; `render/envelope` 10,391 B.
- Dependencies: 57 entries in `[dependencies]`.
- Peak: 4622 MB (latest), 747 MB (earlier, 08:29), 732 MB (d2da). The earlier 747 and 732 were the lower-variance builds; the 4622 figure is the outlier.
- Likely drivers: 1) `io/export/*` (ifc, energy, gbxml/svg) are compiled into the modify unit because the mutation crate mounts them via `#[path]`. Those export folders carry heavy derives and large matchers; this is the single biggest byte contributor. 2) 203 match arms and 7 generic fns across the mutation dispatchers. 3) 57 deps means rustc loads a large metadata set even for small units.
- Proposed split: move `🚪️io/📤️export/*` to one crate per format (`modify-export-ifc`, `modify-export-energy`, `modify-export-gbxml`, `modify-export-svg`), keep the `🧬️mutations/🧙️modify` facade re-exporting the mutation dispatch only. Split `map`, `copies`, `cut` into `modify-map`, `modify-copies`, `modify-cut` (estimated 12-20 KB each). Expected resulting units: facade ~40 KB, export units 10-28 KB each, mutation sub-units 12-20 KB each.

## 2. `semio-s-artifact-bim-model-window-world`

- Manifest: `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/📦️packages/🦀️rust/Cargo.toml`, lib `🦀️.rs`. Source root: `🧊️world/🦀️.rs` (14.8 KB).
- Measured: 5 files, 35,034 bytes. Lib 3 files, 25,089 bytes. Test-only 2 files, 9,945 bytes.
- Dependencies: 60 entries.
- Peak: 4420 MB (latest, 19:14); 847 MB (08:37).
- Likely drivers: source is small, so the cost is not bytes. The 60-dependency fan-out (kit-core, utilities, framework, action-bus, 2d, async, value, etc.) plus the envelope and config modules, which are generic-heavy over the window config types. The peak is 4.4 GB on 25 KB of lib source; that pattern is consistent with the earlier `families-peak.md` finding (generic decode instantiations and unused deps), so the first check is the manifest: how many of the 60 deps are used by the 5 files.
- Proposed split: `envelope` (9.3 KB) to `window-world-envelope`; `config` to `window-world-config`; `actions`, `presence` (small) stay in the facade or join `window-world-config`. Trim dependencies to the used set first. Expected units: facade 10-15 KB, envelope ~9 KB, config ~5 KB.

## 3. `semio-s-artifact-bim-model-window-plan`

- Manifest: `✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/📦️packages/🦀️rust/Cargo.toml`, lib `🦀️.rs`. Source root: `🗺️plan/🦀️.rs` (11.9 KB).
- Measured: 4 files, 16,048 bytes. Lib 3 files, 14,163 bytes. Test-only 1 file, 1,885 bytes.
- Dependencies: 60 entries (same set as window-world).
- Peak: 3128 MB (latest, 19:16); 1198 MB (08:38).
- Likely drivers: 60 deps on a 14 KB lib; the same dependency fan-out as window-world. No derives or generic fns found in the lib files (0 derives, 0 generics), so the peak is dependency-metadata driven, not source-driven. Prime suspect: the 60-entry manifest, with features enabled from `testkit`.
- Proposed split: `config` (1.3 KB + tests) to `window-plan-config`. Main action is manifest trim, not a file carve.

## 4. `semio-s-artifact-bim-model-components`

- Manifest: `🧬️schema/💡️inferences/🪑️components/📦️packages/🦀️rust/Cargo.toml`, lib `🦀️.rs`. Source root: `🪑️components/🦀️.rs` (19.7 KB).
- Measured: 22 files, 206,026 bytes. Lib 18 files, 185,859 bytes. Test-only 4 files, 20,167 bytes.
- Largest: `diagnostics/messages` 29,970 B; `diagnostics` root 22,582 B; `diagnostics/references` 21,675 B; `components` root 19,673 B; `diagnostics/validity` 19,102 B; `mep` 13,502 B; `io/export/gbxml/pairing` 10,052 B.
- Dependencies: 49 entries.
- Peak: 2703 MB (latest, 18:16); 1020 MB (08:29); 976 MB (d2da).
- Likely drivers: 31 derive attributes and 249 match arms, concentrated in `diagnostics`. 21 const/static items (diagnostic message tables). Message tables are data, not generated, but they add lib size without deps.
- Note: the `io/export/gbxml/pairing` file (10 KB) is compiled here, which is an io dependency; move it out with the gbxml export crate.
- Proposed split: `diagnostics/messages` to `components-diagnostics-messages`; `diagnostics/references` and `diagnostics/validity` to `components-diagnostics-references` and `components-diagnostics-validity`; `io/export/gbxml/pairing` to the gbxml export crate. `components` keeps the component model and re-exports the diagnostic crates. Expected units: messages ~30 KB (data-heavy, should be cheap), references ~22 KB, validity ~19 KB, facade ~20 KB.

## 5. `semio-s-artifact-bim-model-bim`

- Manifest: `✏️editor/📦️packages/🦀️rust/Cargo.toml` (package `semio-s-artifact-bim-model-bim`), lib `🦀️.rs`. Source root: `✏️editor/🦀️.rs` (25.1 KB).
- Measured: 24 files, 228,325 bytes. Lib 19 files, 215,472 bytes. Test-only 5 files, 12,853 bytes.
- Largest: `play-app` 28,719 B; `editor` root 25,131 B; `test/fixture` 25,100 B; `commands/export-model` 22,923 B; `args-bridge` 17,918 B; `commands/export-sheets` 15,705 B; `commands/export-schedule-csv` 15,086 B; `manifest` 13,060 B.
- Dependencies: 61 entries (the highest of the five).
- `include_*`: one 14,008-byte JSON fixture under `tests/fixtures`.
- Peak: 2298 MB (latest, 19:20); 1852 MB (08:42). The build log reports 2886 MB against a 1536 MB grant, which is higher than any recorded `.peak`; the two sources disagree and the log figure is the one the build actually hit.
- Likely drivers: 493 match arms (highest in the set) across command dispatch; 46 const/static items; 61 deps; `play-app` and `test/fixture` are compiled into the lib, though fixtures should be test-only. The export commands each pull export-format code.
- Proposed split: `commands/export-model`, `commands/export-sheets`, `commands/export-schedule-csv` each to its own crate; `play-app` out of the lib into a bin or separate crate; `test/fixture` to a `testkit`-gated test crate. Expected units: bim facade ~50 KB after the moves; export commands 15-23 KB each.

## Cross-cutting observations

- Peak does not track source size. window-world and window-plan have the smallest sources (25 KB and 14 KB) but reach 4.4 GB and 3.1 GB recorded peaks, with 60 deps each. Dependency fan-out and feature unification look like the primary driver for these two.
- The modify and components crates hold the largest lib sources; these are where the byte-based carving pays off.
- `cfg(test)` mounts are a small share of bytes in every crate (4-14%), so test-target peak is unlikely to be the main driver.
- Recommended order: (1) trim window-world, window-plan, and bim manifests to used deps (cheap, may cut peak most), (2) carve modify export folders, (3) carve components diagnostics, (4) carve bim export commands and move play-app/fixtures out.

## Caveats

- Peak units are assumed MB; the `.peak` files do not state a unit.
- The module walk is approximate: `#[path]` resolution assumes file-relative paths, and brace matching is naive (ignores braces inside strings). Byte totals are accurate for files reached, not guaranteed complete.
- No build was run; the carve estimates are sizes, not measured peaks.
