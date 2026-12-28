# ⏩️ Faster draw playground starts: reusing a finished browser completion (23 Dec, read only, nothing changed)

Paths: `PG` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `CO` = `OS/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion`.

## Answer first

- Not only a declaration. Draw needs two small code changes and test vectors.
- It would help **only a second start of the same source cut** (`--source-cut-digest`). After a guest source change the digest is new and emitter plus component are built again, for bim and wfc too.
- A `components describe draw` run (guest-29) cannot produce the completion today.

## 1. The bim / wfc completion

- Declared in code, not in data: `PG:145` `reusablePlugin = bim (with a verified retained emitter) | the five wfc variants → "wfc"`.
- Produced: during a prepared source-cut build, `OS/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:330` attaches `publishPreparedBrowserCompletionV1` (`CO/🟦️.ts:32`) when `preparedBrowserCompletionEnabledV1` (`CO/🟦️.ts:27-29`) holds: `sourcing`, or a plan with one pass, one package, no job, no dependency.
- Stored: `<built modules root of the cut digest>/.c/<directoryName>/completion.json`; fields (`CO/🧬️schema/🔣️.json`): version, sourceCutDigest, plugin, cratePath, package, profile, modelGeneration, emitterPin, browserReceiptSha256.
- Consumed: `PG:146-153` calls `withReusablePreparedBrowserCompletionV1` (`CO/👓️reading/🟦️.ts:86-95`) when there is a retained overlay, react + prototype, an emitter pin, and **boot and selection are exactly that one plugin**. Missing file → build (`false`); any mismatch → error.
- Checked on reading (`CO/👓️reading/🟦️.ts:103-171`): cut digest, profile, plugin, crate path, package, emitter pin (`:39`), model generation and component receipt, browser receipt digest, every browser file digest with source tree, provenance and cut digest (`verifyInspectedBrowserReceiptV1`, `:145`), host/guest contract equality (`:142`), exact file lists and a re-check under held leases.

## 2. What draw lacks

- Draw boots three components (`draw`, `draw-fsm`, `stdio`). `preparedBootSelectionsV1` (`PG`, `selections: [boot]` unless factories or serial growth) builds them in one run, so the singleton rule is false and **no draw completion is ever written**.
- The reuse branch accepts one row and requires `boot.size === 1`.

## 3. By-product of a guest run

No. Publication needs a prepared playground cut (`options.preparedCut`, `requirePreparedComponentCutV1`): the completion is keyed by that cut's digest and its live proof. `components describe` (`🚀️release/🟦️.ts`, `describeComponentsV1`) passes `facet` (default `model`) and `snapshotSources`, never a prepared cut. Making describe produce it would need a second identity path; not recommended.

## 4. What must stay checked

All of section 1, plus: every booted component has its own completion (no partial reuse); all completions carry the digest of the cut being served (`requireCompletionRosterV1`, `CO/🟦️.ts`/reading `:69-72`); a miss builds, a mismatch refuses and never falls back silently.

## Edit list (not applied, not prepared: more than a declaration)

1. `CO/🟦️.ts:28` — `variant==="sourcing"||variant==="draw"||(…)`: publishes one completion per draw boot component.
2. `CO/👓️reading/🟦️.ts:86-95` — `row:Row` → `rows:readonly Row[]`; return `false` if any row lacks `completion.json`; keep `expectedEmitter` for every row (check `:120` "Expected emitter requires a singleton completion": that guard is for factory rosters only, keep it).
3. `PG:145-149` — `reusablePlugin` → a set of boot plugin ids: for `draw` the boot closure, for bim/wfc the one plugin; condition `boot` and `selected` equal that set; pass all rows.
4. `OS/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts:51-52` — unchanged (non-sourcing publishes receipts from the staged files).
5. Tests: `CO/🧪️tests/reusable-completion.json` + `.test.ts`: add "one of three missing → miss", "one of three differs → error"; `CO/🧪️tests/prototype-completion.json`: draw enabled for three packages.

Not verified: whether `stdio`'s and `draw-fsm`'s targets have a `directoryName` (publication needs it for `targets[0]`), and whether publication works inside a three-package run as it does for sourcing. Both show in the tests or the first start. Claims: nobody edits `PG` (checked); the `CO` files were not checked for claims.

# ♻️ Input-keyed reuse (24 Dec)

## Why a new cut rebuilt
- surface/editor/node graph: stored under `products/c/<cut digest>/`, looked up only on a `--source-cut-digest` restart; the lane key holds cut digest and cut path.
- draw component: same cut root, no lookup for draw.
- emitter: already global and judged by input digests; why it recompiled needs its start line.

## Store: `🏃️process/📦️artifacts/♻️input-store` (`.cache/f/inputs`, ledger area `input-products`, 1.5 GiB taken from `run-records`; native root unchanged at 8.9 GiB)
One folder per entry; every stored byte is re-hashed on lookup; a miss names the first differing input or fact; newest 3 per product.

## Engines: in `buildWasmWebV1`, after source admission, before compiling
Key: admitted sources (paths relative to the source root), every `Cargo.toml` above them, the locks beside, `rust-toolchain(.toml)`, `.cargo/config(.toml)`; compiler arguments without the lane's build/target dirs; `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS`, `CARGO_PROFILE_*`, wasm32 rustflags, `WASM_BINDGEN_*`, `RUSTC_BOOTSTRAP`; wasm-pack/wasm-bindgen commands; content of the post-link tools; package fields; threads; host; `🕸️wasm-build/♻️reuse/🟦️.ts`.

Builder code in the key is that one module only (it writes `package.json` and chooses the facts). Lane, custody, leases, progress and publication code is out: it does not change output bytes. A change that alters output must alter an argument, variable, tool or that module.

## Unit cache
The engine compiles already run through the unit cache: the running surface build has `RUSTC_WRAPPER` and `SEMIO_UNIT_CACHE_*` from the compiler admission chain. `unitCache: false` only drops a second wrapper of the lane view; left as is.

## Limits
- Not run end to end: `buildWasmWebV1` with a real compiler was not exercised.
- A closure with a workspace build script is never reused; the package is named (none of the three engines has one today).
- A reused wasm carries no path of the new cut (`trim-paths = "object"`).
- The first start after this change builds and fills the store; the next one can hit.
