# Wasm tool pins: provisioned copy not seen, stale pin not upgraded

## Root causes

1. g1-m15-106 ("wasm-pack was provisioned but reports -"): `prepareDependencies` (`⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts`) installs cargo tools with `CARGO_HOME` of the compiler store lane. On macOS that lane is a child image (`~/.l/<id>/x/p-<hash>/m/cargo/home/bin`), whereas the tool registry locates the `cargo` family at the rust partition (`.cache/b/r/m/cargo/home/bin`). The install succeeded, the registry never found it: status `missing`, found `-`. Reproduced here with wasm-bindgen: the lane held 0.2.129, the registry still saw 0.2.126 from `~/.cargo/bin`.
   Second defect: `ready()` of non-binding tools probed the bare name through `PATH`, so any ambient copy of the right version skipped the install and hid the missing provisioned copy.
2. g1-server cache gc: `verifyToolsAfterGcV1` only repaired when pinned paths were missing; a registry that failed verification (wasm-bindgen 0.2.126 vs 0.2.129) printed `probeFailed` and exited 1 without running `tools setup`.

## Fixes

- `cargoToolCommandV1` (new, `🦀️cargo/🕸️wasm-bindgen/🟦️.ts`): projects `<home>/bin/<name>`; `wasmBindgenCargoCommandV1` delegates to it. Test in `🧪️tests/🕸️wasm/bindgen.ts`.
- `tool()` in the native dependencies script: probes the exact executable under `CARGO_HOME` for every cargo tool (never `PATH`), fails if the installed copy still differs, and mirrors the executable to the stable partition home the registry and `cache gc` pins use (atomic copy, re-probed). Runs on the already-ready path too, so a pin that moved is upgraded zero-touch and a lane copy is published without recompiling.
- cache gc `🛡️tool-pins`: a failing registry verification is now repaired through `tools setup` (stale pin or not), then verified again; the `probeFailed` message was removed. Existing test "a missing pinned path or a registry that fails verification is repaired..." covers it.

## Verification

See the final chat report for the `tools setup` and `tools verify` outcome.
