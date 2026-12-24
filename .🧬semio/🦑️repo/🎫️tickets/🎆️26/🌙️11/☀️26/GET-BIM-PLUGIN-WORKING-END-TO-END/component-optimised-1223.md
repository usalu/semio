# An optimised BIM component

## Result
The premise does not hold: the component on port 6320 is **not** an opt-level 0 build. A release build would not bring "Add Material" from about 766 ms of guest time to under 100 ms.

**Recommendation:** profile the action before building anything. A compiler change is not where a sevenfold gain is.

## 1. What is really built
`.cargo/config.toml` has no `prototype` or `release` profile. The repo generates them as `--config` selectors (`🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile`), and `semio-hub-bim-component` is on the "lean" list.

| Setting | prototype (served now) | release |
|---|---|---|
| opt-level, all crates by default | "s" | "s" |
| codegen units / LTO | 16 / off | 16 / off |
| hot framework crates (constraints file) | 2 or 3 | 2 or 3 |
| nine BIM `values` and `window` crates | 1, 64 units (`.cargo/config.toml`, inherited from dev) | "s", 16 units (release does not inherit dev) |
| debug assertions, overflow checks | on | off |
| host crates (build scripts, macros) | 0 | 0 |

Evidence: the rendered selectors (printed for this crate); the unit history, whose wasm rows are all `prototype+lto-off` with 16 units (64 for the capped crates); and `browser-wasm-profile-0657.md`, which read the same from a compiler receipt.

`SEMIO_BUILD_MODE` decides the mode. `--profile` must match it or describe refuses. From reading the code, release mode needs no permission, seal or catalog that is missing. It does also build a release descriptor emitter natively. Release describe has never been run for BIM here.

`snapshot-build.sh` fixes `SEMIO_BUILD_MODE=prototype`, so it cannot be used. `playground-cycle.sh` starts the prototype playground. `planb-serve.sh` can serve a release component (below).

## 2. What a release build costs
- A new profile shares no units with prototype, so everything compiles again (about 1,168 units). Earlier prototype builds needed hours including retries.
- Largest recorded peaks (prototype, same opt-level, so release should be close): component link 3781 MB, IFC catalog entity crates up to 3595 MB, `bim-model-snapshot` 3223 MB, `semio-hub-bim` 3128 MB.
- The nine capped BIM crates peaked at up to 1556 MB at opt 1 with 64 units. Their peak at "s" with 16 units is unknown, and the cap was added to fit a worker's memory grant. If one fails, it needs the same opt 1 / 64 units in release.
- Disk: a second set of outputs in the lane. The prototype lane I measured held 3.8 GB. The funded image is 11776 MiB, so the storage gate may refuse.
- No crate needs a lower level for the IFC tables now. Do not raise anything to opt 3 across the board on this machine.

## 3. Middle way: opt 1 or 2 for every wasm package in dev
Nothing to do. Component prototypes of every plugin already get "s" (lean or thin), with hot crates at 2 or 3. Opt 1 would be a step down. The opt-level 0 default applies to native code, not to these components.

## 4. wasm-opt on the finished component
Binaryen 130 is in `.cache/b/t/m/binaryen`. It takes core modules, not components, so I used a copy of the transpiled core (214 MB, 195 MB of it code).
- `-O1`: stopped by my watchdog at 3084 MB after 9 s.
- No passes: cancelled by the memory warden at 2851 MB after 10 s.
- The repo's estimate is 768 MB plus 32 MB per input MB, about 7 GB, and its policy runs no passes above 128 MB.

So there is **no optimised module to measure**. Nothing under `~/.frz` was changed.

**Side effect:** I ran `wasm-opt` without a capacity grant. In the same memory sample the warden cancelled the port 6320 server (`planb/serve.mjs`, pid 28380) as well. I restarted it, and the warden cancelled that one too (pid 40607, no grant, memory at "warn"). `planb-serve.sh` now starts the server under `repo capacity run --memory=1024`; at about 05:25 that start was still waiting for the capacity ledger behind the native check. It serves as soon as it is admitted (check `curl http://127.0.0.1:6320/` and `~/.frz/planb/serve.log`). Measurements taken from 05:18 on 23 Dec until then are invalid, and browser state held by the old server process may be lost.

## Next step: find the time
- Repeat "Add Material" several times. If the first is much slower, it is V8 compiling a 214 MB module lazily, or a cold cache.
- Profile the guest (`bim-worker-profile.ts`, `bim-wasm-profile-symbols.py`; the module has no names). Earlier profiles (`bim-house-worker-profile.md`) put the time in a cold whole-model inference (`ModelInferenceSession::try_sync` / `step_cold`), and `perf-preview-render.md` notes a deep snapshot compare in `with_inference`. Whether a material edit triggers either is not verified.

## If you still want the release build
It tells you how much of the 766 ms is assertions, checks and the nine capped crates. Start it after the native check ends, from the snapshot you want:

    sh release-component-build.sh /Users/ueli/.l/3f08/c/b8c38b53d30b

The component is copied to `~/.frz/bim-component-release/`. To serve it on 6320 (this replaces the served module, so stop measuring first):

    BIM_COMPONENT=$HOME/.frz/bim-component-release/semio_hub_bim_component.wasm sh planb-serve.sh --module

The script passed a shell syntax check only.
