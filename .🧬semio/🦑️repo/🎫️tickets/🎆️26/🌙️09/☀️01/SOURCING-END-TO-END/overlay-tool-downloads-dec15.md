# 🔎 Overlay re-downloads the pinned Rust tools on every launch (2026-12-15)

Read-only investigation. No files were edited and no git command was run.

Shorthand: `FW` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` (the repo-lib module tree). `CACHE` = `FW/⚡️caching`.

## 1. Where the provisioning lives

- Bootstrap download: `FW/🏗️build/🧰️tool-setup/…` (tool pins and groups) and `CACHE/🚀️bootstrap/🛠️tools/🦀️rustup/📥️bootstrap/🟦️.ts`.
  - `provisionRustupBootstrapV1` / `provisionRustupBootstrapOwnedV1` fetch `rustup-init` from `https://static.rust-lang.org/rustup/archive/<version>/<host>/`, pinned by SHA-256.
  - `downloadRustupBytesV1` emits the `rustup:download:<bytes>` progress resource.
- Toolchain install: `CACHE/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts` (`RUSTUP_HOME`, `CARGO_HOME`, `pinnedCargoToolsEnvironmentV1`).
- Pins:
  - Rust channel: `/Users/ueli/Documents/semio/rust-toolchain.toml` (`nightly-2026-07-20`).
  - cargo-nextest 0.9.140 and cargo-llvm-cov 0.8.7: `🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json` lines 791–880 (`cargo` block, with per-host distributions).
  - Tool groups including `cargo-nextest` and `cargo-llvm-cov`: `FW/🏗️build/🧰️tool-setup/🔣️.json`.
  - Progress text "Downloading the pinned {tool} {version} for {host}": `toolchains/🔣️.json:718`. Only the slice-lab classifier (`FW/🧪️testing/🔬️slice-lab/🟦️.ts:144`) matches the log line.

## 2. Install root and why the overlay does not reuse the main tree

- The tools root comes from `repositoryCacheStorePartitionRootV1(store, workspace, "tools")` (`CACHE/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts:142`). That calls `repositoryCachePartitionRootV1` → `repositoryCachePartitionRootDataV1` (`CACHE/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts`), which resolves `machinePathV1(workspace, ".cache/b/t")`.
- Inside the tools image: `RUSTUP_HOME = <root>/r`, `CARGO_HOME = <root>/b`, bootstrap under `<root>/i/<version>-<host>`, temp under `<root>/u` (`CACHE/🚀️bootstrap/🛠️tools/🦀️rustup/📥️bootstrap/🟦️.ts`).
- Partition policy: `CACHE/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json` `partitions.tools.directory = ".cache/b/t"`. Other partitions: `rust` `.cache/b/r`, `graph` `.cache/b/g`, `dependencies` `.cache/b/d`, `products` `.cache/b/p`, `state` `.cache/b/s`.
- `machinePathV1` (`FW`… `🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts:62`) resolves against the machine state. The state is the workspace's `.cache`, unless `SEMIO_MACHINE_STATE_DIRECTORY` is set (`machine-state/🧬️schema/🔣️.json`). Only `.cache/b/l` and `.cache/b/c` are shared through `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`. The tools partition is not shared.
- The overlay: `withShortLandSourceOverlayV1` (`FW/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts:62`) allocates `~/.lv/o/<3f08>/o-<rand>/w` (`overlayRoot`). It does not map the overlay back to the main checkout. `callerMachineWorkspaceV1` (`CACHE/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts:88`) only maps command-snapshot paths, and the overlay is not one. So `machinePathV1(overlayW, ".cache")` is the overlay's own empty `.cache`.
- `materializePlaygroundSourceOverlayV1` (`FW/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🟦️.ts`) copies the cut with `cp` and filters out `resolve(source)/.cache` (`machinePathV1(source, ".cache")`). The cut is also built with `.cache` in `excludeRootEntries`. Result: the overlay `.cache` is always fresh, so the tools image, `rustup`, `cargo`, and the `.cache/f/machine.json` storeRoot are all missing.
- Main tree state, for comparison: `/Users/ueli/Documents/semio/.cache/b/t/` holds `fixed.dmg` (8.6 GB) and `image.json`. `.cache/f/machine.json` carries `storeRoot: /Volumes/semio-store` (a shared fleet store).

## 3. Host-shared stores

- Fleet content store (CAS): `CACHE/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts` `fleetBlobStorePathV1` (`storeRoot/<policy.storeDirectory>/<sha2>/<sha256>`). `fleetStoreRootV1` (`FW/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts:62`) reads `<machine state>/.cache/f/machine.json`. The overlay has no `machine.json`, so `storeRoot` is undefined and the pinned archives are fetched again over the network. This is a second reason the downloads repeat.
- Host caches exist under `~/Library/Caches/semio` (used by `🪪️agent-sessions/🗄️store`, `🌡️host-capacity`, `🔒️leases/🧭️order/🗂️registry`) and `engine-references`. None is a tool store for rustup or cargo tools.
- Answer: no per-host rustup or cargo-tools cache exists. A host-wide store could be built on `fleetBlobStorePathV1` (CAS) plus `SEMIO_MACHINE_STATE_DIRECTORY`, but it does not exist yet.

## 4. Proposed clean fix

- Resolve every overlay to the main checkout's machine state. In `CACHE/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts` (`callerMachineWorkspaceV1`) and `FW/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🟦️.ts` (`materializePlaygroundSourceOverlayV1`), set the machine state of an overlay to the source checkout's `.cache` (declared via `SEMIO_MACHINE_STATE_DIRECTORY`, see `FW/🏗️build/🏠️machine-state/🟦️.ts` `machineStatePathDeclarationV1`). The overlay then uses the main tools image, the fleet store and `f/host-log` without copying them.
- Read-only sharing of the tools partition: do not share writable. In `CACHE/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts` (`withRepositoryToolingStoreV1`), add a read-only projection of the source's `.cache/b/t` image (`repositoryToolingRetirementReadContextV1` is the existing read path). Keep the bootstrap lease (`rustup:bootstrap`, shared mode) so concurrent readers do not race the installer. Needs verification: the tools image is a mounted `fixed.dmg` on macOS.
- Make the fleet store the single host store: keep `fleetStoreRootV1` and `fleetBlobStorePathV1` as the only archive cache, and resolve `storeRoot` from the source checkout as well (not from the overlay).
- Add a test for the overlay case in `CACHE/🚀️bootstrap/🛠️tools/🦀️rustup/📥️bootstrap/🧪️tests/` (expect no `rustup:download` when the source `.cache/b/t` is present).
- Do not copy the tools image into the overlay. It is 8.6 GB; a copy would be charged to `sourceOverlayAllocationV1` and push the overlay over the space floor.

## Open points (not verified at runtime)

- I did not run a launch. The conclusions come from the code paths above and from the file listings in `/Users/ueli/Documents/semio/.cache`.
- I did not confirm whether `~/.lv/o/3f08/o-*/w/.cache` is empty before launch, and I did not open `fixed.dmg` or `image.json`.
- Whether the `SEMIO_MACHINE_STATE_DIRECTORY` route fits the lease rules needs a check against `withResourceLeases` and the `rust`/`tools` partition budget (`🔣️policy.json`).

## Design and result (2026-12-15, implementation)

Shorthand: `M` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state`.

### Judgement

- The audit's two routes were not taken. `SEMIO_MACHINE_STATE_DIRECTORY` pointing at the source `.cache` moves every `.cache` path (graph, runs, rust, leases) into one namespace and gives the overlay's nested graph service the same identity as the main one (`machineStateIdentityV1` exists to prevent exactly that). A new read-only projection inside `withRepositoryToolingStoreV1` would add a second custody mode to a 62 KB store opener and still could not record use leases.
- The mechanism that already exists is `shared.prefixes` plus `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`. `playgroundChildEnvironmentV1` already sets that variable to the original checkout for every cut child, and `machineSharedRootV1` already roots `.cache/b/l` (lease store) and `.cache/b/c` at it. Snapshot lanes get the same effect physically: `s/repo-4/.cache/b/t/fixed.dmg` and `m` are symbolic links into the main image, `f/machine.json` is a link too. The overlay had neither link nor prefix, so it created its own 8.6 GB `t` image (observed at `o-418f149ad4bd/w/.cache/b/t`, empty `m`) and found no `machine.json`.
- Fix: two schema entries. `.cache/b/t` (the tools image, shared by path, never copied) and `.cache/f/machine.json` (the machine identity; only that file, not `.cache/f`, whose graph state, runs and checkpoints must stay per checkout). The lease store is already the live one, so the overlay opens the tools image under the very same leases and use records as the main tree (shared mode `rustup:bootstrap` etc.); nothing is written beside the main tree's lease keys. The main tools mount holds `r/…/toolchains/nightly-2026-07-20-aarch64-apple-darwin`, `receipts/cargo-nextest.json` and `native/cargo-nextest`, so the overlay finds the pinned tools installed and skips rustup and the fleet-store miss.
- The three path implementations (TypeScript, `.mjs`, Rust) read `shared.prefixes` from the one schema, so no code changed. Rust matches component-wise, TypeScript and `.mjs` by `prefix + "/"`, so `machine.json.tmp` and `tx` are not shared (vectors).

### Changed files

- `M/🧬️schema/🔣️.json`: `shared.prefixes` += `.cache/b/t`, `.cache/f/machine.json`.
- `M/🧪️tests/🧫️fixtures/shared.json`: 9 language-agnostic vectors (tools image, image record, partition itself, sibling `tx`, machine identity, sibling `machine.json.tmp`, rest of `f`, graph stays, no declared live root). Read by TypeScript (`lane-root` test with its Python oracle) and by the Rust `shared_store_root_vectors` test.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🧪️tests/overlay-tools.test.ts` (new): an overlay child resolves the tools image and `machine.json` (`fleetStoreRootV1` returns the original's `storeRoot`, and `undefined` without the declaration), `g` and `f/runs` stay in the overlay; every vector agrees with an independent SQLite evaluation of the prefixes.

### Results (`repo test-file`)

- `overlay-tools.test.ts` 3 pass; `M/🧪️tests/🟦️.ts` 23 pass; `dependencies-state.test.ts` 2 pass.
- `lane-root/🟦️.ts` 20 pass, 1 fail; `child-environment.test.ts` 1 pass, 1 fail. Both failures are pre-existing and identical before the change: they assert that `.cache/b/r`, `d` and `p` images also resolve to the original (the earlier `graph-service-rust-image-requirement.md` fix listed `r`,`t`,`d`,`p`; that schema edit is gone from the working tree, only the tests were restored by the Dec 14 merge). Not touched here: sharing `r`/`d`/`p` is a separate decision (cargo target and Nx cache in `r`, products retention in `p`). Adding the three prefixes would turn both green.
- Rust `shared_store_root_vectors` not run (no cargo builds allowed); the new rows only use shapes the existing rows cover.

### Needs a live launch

- That the nested `repo service host run` in a `--source-cut` overlay inherits `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` (the absent overlay `b/l` and `b/c` say yes) and then logs no `rustup:download` / `Downloading the pinned cargo-nextest` lines, and creates no `o-*/w/.cache/b/t`.
- That opening the main tools image from the overlay does not stall on the main tree's leases (same lease keys; the main tree is its own concurrent consumer today).
- The running launch 77 uses the cut taken at its start, so it is not affected; the next launch is the first to see the change.
