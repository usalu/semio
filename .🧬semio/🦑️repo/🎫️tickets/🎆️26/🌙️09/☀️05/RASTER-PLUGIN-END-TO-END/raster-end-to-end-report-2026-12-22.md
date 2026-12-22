# Raster end to end, 2026-12-22 (g1-m18)

Status: in progress. Not yet verified: full compile, wasm component, served playground, browser workflows, raster Rust tests.

## Verified
- Raster TypeScript: 23 package-owned files pass with Bun. Rerun after the selection crate split: 259 tests, 0 failures (this count includes the Paint2dHost and operation-progress framework files).
- Process identity: 20 tests pass with the authored Linux module.
- Root, framework, hub and layout workspaces resolve with `cargo metadata --no-deps`.

## Changed
- Raster paged receiver, stdio image snapshot derives and shared byte-vector receiving: see `raster-paged-receiver-completion-2026-12-22.md`.
- Raster `authoring-law` tests are gated with `#![cfg(test)]`.
- New crate `semio-s-artifact-raster-raster-selection`. The model crate exceeded the admitted 262,144 source bytes; it is now about 233,680 and the selection crate about 69,290.
- `semio-plugin-host-guest-runtime` is a production dependency of the plugin host routers crate, because `owned-query.rs` imports it.
- Hub `Cargo.toml` has the `semio-s-artifact-layout-original-body` workspace entry that the member manifest from g1-m17 inherits.

## Launches
- play4 to play7 stopped on a missing hub workspace entry, a `pixels-codecs` manifest that replication had reverted, a `png_encoding` module already fixed by g1-m17, and the model source limit.
- play8 stopped after 752 component units: the 11.5 GiB native build volume had 2,044 MiB free and the build reserves 2,048 MiB. The host disk was not full (about 25 GiB free).
- The volume later had 4.9 GiB free. This session removed nothing from it: its one removal command, for its own idle descriptor lane, was refused by a safety check.
- play9 started at 11:33.

## Incident: authored files overwritten
- At 06:18 this session wrote `process/identity/linux/🟦️.ts` and `identity/tests/linux-birth.json` because they were absent here.
- g1-server had published both at 06:10:46, still waiting to be applied here. The newer 06:18 writes replaced them for every machine.
- At 06:30 the authored bytes were restored from the store and checked by SHA-256 (`16306ca6…`, `0803cf44…`).
- Rule: a file missing on disk is looked up in the store journal before anyone writes it. `0 events behind` means read, not applied.

## Open for others
- The layout `original_body` split (g1-m17) is half published: hub `compositions/layout/🦀️.rs` still uses `semio_s_artifact_layout_layout::original_body::{QUERY_KIND, QUERY_FACTORY}`, which no longer exist, and the new crate does not define them. The hub layout composition is not expected to compile until that lands.
- `--help` and `--help.pub` in the repository root are a key pair created at 05:55:45 by an unknown owner. Blocker `g1-m18-582`.
