# 🧠️ Why `semio-os-mcp-plugin-runtime` needs 9 GB, and why it is built so often

28 December 2026. Read only: nothing compiled, no network. **All sizes in GB after a repair are guesses.** Counts come from a small text parser over the manifests and sources (about right, not exact).

## Answer in short

- **Memory:** one call, `GuestPollSession<KernelPollOutput, …>`, makes this crate generate the typed native decoder for the whole poll output of a guest: about **141 types, 126 enum variants with data, 630 fields**. It is very likely most of the 9 GB (not measured).
- **Rebuilds:** the direct dependency `semio-plugin` is used for **4 names**, and alone brings **135 of the 540 packages** below this crate (204 of the 511 source files changed since 25 December).
- **New fact:** the repo compiles with **`nightly-2026-07-20`** (`rust-toolchain.toml`, `-Z threads=0` in `.cargo/config.toml`). So `-Z` options exist and the mono items can be counted.

## (A) Generic code generated here

The library is 19 files, about 3,600 lines without tests. The `folder-pair` sources in the same folder tree are another package.

| Where (`🏠️workspace/…`) | Call | Types fixed here | Size (guess) |
|---|---|---|---|
| `📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs:23,37` | `GuestPollSession::<T,R>::new` | `T = KernelPollOutput`, `R = GuestPollNoReceiverState` | **huge** |
| same `:139` | `drive_step` → `deliver_step` → `OriginalJsonOutputSource<T>` → `T: NativeReceive<DslValue>` | the whole `TurnResult` tree | **huge** (this is the decoder) |
| same `:62,90,122,139` | `open_step`, `next_input_step`, `drive_step`, `close_step` (the session and `GuestPoll<T,R>` state machines, 30 stages, about 130 KB of dense source) | the same | large |
| same `:129,131` | `event_input`, `json_shape` | `EventJsonSource` (writing, not generic per type) | small |
| `📂️documents-and-backbone/🦀️.rs:104,105` | `CommandDriverRegistry<1>`, `RejectedCommandBuildRegistry<1>` (and `CommandBatch…` methods) | const 1 | small |
| `🧩️artifact-app-frames/🦀️.rs:574` | `async fn exchange_scoped` (own code, one big future, ~170 lines) | – | medium |
| `💡️inference-route-and-actions/🦀️.rs:21,34,49` | `settle_turns`, `drive_origin`, `infer_real`; calls `register_plugin`, `infer`, `register_step` (not generic) | own futures | medium |
| same `:96`, `🧫️initial-document/🦀️.rs:38,46`, `🔀️extension-router` `json_to_pack` | `to_json_string`, `from_json_str::<T>` | inference roster, `IoImport`, `IoPayload`, `ArtifactInferenceResultV1`, `DslValue` | small |
| `💰️budgets-and-limits/🦀️.rs:11` | `serde_json::from_str` | `GuestRelayOperationRequest` | small |
| `💰️budgets-and-limits` `with_headless_identity` | native encode continuation | one closure | small |
| `block_on`, `resolve_ready` | executor wrappers | kernel futures (bodies are compiled in the kernel) | small |

**The three or four that are probably most of it:** (1) the receive machines of the `KernelPollOutput` tree, far ahead; inside it (2) the UI patch subtree and (3) the `Effect` variants; then (4) the session state machines.

### Why the decoder is so big

- `derive(NativeReceive)` writes `impl<I: NativeValueSource + ?Sized> NativeReceive<I> for T`. It is **generic over the source**, so the owner crate (`semio-framework-kernel`, …) generates nothing. The first crate that names a concrete source pays for all. Here: `DslValue` at the root, `dyn NativeValueSource` below.
- Each record and each variant payload gets its own `NativeRecordCore<I, N, C>`: `plan`, `apply`, `close_plan`, `close_poll`, about 25 trait methods, and about 18 arm methods.
- Each field gets its own `machine::field_*::<I, N, FieldType, …, C>`: about 11 functions.
- Rough estimate: 210 record machines × 40 + 630 fields × 11 ≈ **15,000 instances**, then LLVM with `opt-level = 1` and ThinLTO over the codegen units (16 by default without incremental).

### Which types are large trees

| Tree | Decoded here? | Size |
|---|---|---|
| `KernelPollOutput` → `TurnResult` | **yes** | 141 types: 86 structs, 43 enums, 126 data variants, 632 fields, 12 hand-written impls |
| of that: `UiTurnPatches` → `UiPatch` (`semio-ui-contract*`) | yes | **84 of the 141 types** (the trees overlap) |
| of that: `Effect` | yes | 59 variants; its subtree has 24 types, 220 fields |
| `AppFrame`, `AppCommand`, `DocumentArchivePack`, `HistoryLog` | **no** | decoded by non-generic functions in `semio-os-channel` / `semio-os-history`; only called from here |
| `Event` | written only | `EventJsonSource`, compiled in its own crate |

### Does another crate generate the same?

- **`GuestPollSession` has no other user**: of 1,030 workspace members, only this crate depends on the session crate and instantiates it. So the hub, the kernel and the plugin host do not compile this decoder again.
- **The record machine itself is shared** by every native decoder. A leaner record machine helps them all. That the other heavy decoder crates (`semio_plugin_actor_input_decoder` 3.0 GB, `semio_draw_member_decode` 3.6 GB) are heavy for the same reason is a guess.

### Where a non-generic function could fix the types once

| Crate (owner) | What | Types |
|---|---|---|
| new small crate over `semio-framework-kernel-ui` | a concrete receiver with **non-generic** trait methods that forward to `UiTurnPatches`' receiver for `dyn NativeValueSource` | the UI patch tree |
| new small crate over `semio-framework-kernel` | the same for `KernelPollOutput` (it uses the one above) | the rest of the turn result |
| `semio-framework-value-native-record-machine` (long term) | erase `N` behind a small vtable, so that `plan/apply/close` exist once per source, not once per type | all decoders |

Why non-generic trait methods: they are compiled in the crate that declares them and pull the generic code there. A plain `pub fn` that only returns the generic receiver does not. The receiver stays inline, so no allocation. `GuestPollSession` then takes the new concrete type as `T`.

## (B) What changes

Below this crate: **540 packages, 582,000 lines** (path and workspace dependencies, build dependencies included, no dev-dependencies; the other count of 564 was made differently).

Two measures, both with limits: `git log --since=2026-12-18` over `🧰️framework` shows only **14 commits** (about one a day, the last on 27 December 04:35), and file times since 25 December can count a rewrite with the same text.

### The 15 packages that change most

| Package | Commits of 14 | Files since 25 Dec | Hours with a change | Direct? | Path from this crate |
|---|---|---|---|---|---|
| `semio-plugin-instance-typed-ops` | 11 | 11 | 9 | no | `semio-plugin` |
| `semio-plugin-instance-jobs` | 10 | 12 | 7 | no | `semio-plugin` |
| `semio-plugin-document-media` | 9 | 7 | 6 | no | `semio-plugin` |
| `semio-os-store-document` | 7 | 9 | 7 | no | `semio-os-kernel` |
| `semio-plugin-runtime-ops` | 11 | 8 | 3 | no | `semio-plugin` |
| `semio-plugin-reactor-turn` | 9 | 6 | 5 | no | `semio-plugin` |
| `semio-plugin-instance-commands` | 12 | 4 | 2 | no | `semio-plugin` |
| `semio-plugin-instance-app` | 12 | 2 | 2 | no | `semio-plugin` |
| `semio-plugin-decl-surface` | 10 | 5 | 3 | no | `semio-plugin` |
| `semio-plugin-instance-dispatch` | 11 | 5 | 2 | no | `semio-plugin` |
| `semio-plugin-instance-render` | 10 | 3 | 3 | no | `semio-plugin` |
| `semio-os-kernel` | 11 | 2 | 2 | **yes** (13 of the 27 direct dependencies reach it) | direct |
| `semio-os-store-engine` | 7 | 10 | 5 | no | `semio-os-kernel` |
| `semio-plugin-instance-members` | 9 | 5 | 3 | no | `semio-plugin` → `…instance-app` |
| `semio-plugin-instance-ladders` | 10 | 3 | 2 | no | `semio-plugin` |

The crate itself changed in 11 of the 14 commits. The `semio-plugin*` rows are the **guest** side (what runs inside the wasm plugin); this crate is the host.

### How often something changes, by closure

| Closure | Packages | Files changed since 25 Dec | Hours with a change | 10-minute slots |
|---|---|---|---|---|
| this crate today | 541 (with itself) | 511 | 59 | 135 |
| without `semio-plugin` | 406 | 307 | 52 | 96 |
| `semio-plugin-host-poll-session` | 386 | 299 | 50 | 93 |
| `semio-framework-kernel` | 207 | 113 | 29 | 45 |
| `semio-framework-kernel-ui` | 109 | 45 | 17 | 26 |

So moving the decoder into the session crate would **not** help much (it reaches `semio-os-kernel` through the guest runtime). It belongs next to the kernel types.

### Direct dependencies needed only for a small part

| Dependency | Used for | Alone brings |
|---|---|---|
| **`semio-plugin`** | `document_backbone_binding` (3 names; defined in `semio-plugin-actor-host`) and `inference_child_dependency` (a one-line `format!`, in `semio-plugin-decl-registry`) | **135 packages** |
| `semio-framework-async-sync`, `semio-framework-job-worker`, `semio-framework-value-native-decoding` | no name found in the crate's sources (a macro or a feature could still need them; not checked) | nothing alone |
| `semio-os-mcp-probe-document` | one constant, `PROBE_SURFACE_ID` | 1 package |
| `semio-os-mcp-schema`, `-catalog`, `semio-framework-artifact-reference`, `…-decoding-continuation`, `semio-plugin-host-poll-events` | one or two names each | nothing alone |

## (C) Proposals, largest effect first

### 1. Compile the turn-output decoder once, next to the types

- **Change:** two new crates as in the table above (`…/🎠️kernel/📥️poll/🛬️receive`, and one for the UI patches), with `opt-level = 1` and their own memory grant; `🔁️native-poll/🦀️.rs:23` uses the new type.
- **Memory (guess):** this crate from 9 GB to 1–2 GB. The decoder crates hold the rest, split in two, each perhaps 3–5 GB.
- **Rebuilds:** the heavy parts change in 29 and 17 of the hours above instead of 59.
- **Risk:** medium. About 25 forwarding methods per receiver; the optional seed template must be forwarded or given up (start-up speed of a turn). Must be checked first that the generic code really moves (see "Measure").

### 2. Do not decode UI patches into UI types in a headless host

- **Change:** a headless turn result whose `ui_patches` is a plain `DslValue` (or skipped); this crate only reads them in a trace line. Files: `🎠️kernel/🦀️.rs` (beside `KernelPollOutput`), `🔁️native-poll/🦀️.rs`.
- **Memory (guess):** about half of the decoder code (84 of 141 types).
- **Rebuilds:** none by itself. With 1, the second new crate is not needed.
- **Risk:** medium. **Not checked:** whether the guest waits for a `ui_patch_receipt` acknowledgement, and whether `validate_ui_patch_receipt` must still run.

### 3. Drop the dependency on `semio-plugin`

- **Change:** depend on `semio-plugin-actor-host` for the binding; move `inference_child_dependency` to `semio-framework` beside `INFERENCE_DOCUMENT_DEPENDENCY`. Files: this `Cargo.toml`, `📂️documents-and-backbone/🦀️.rs:133-158`, `🧩️artifact-app-frames/🦀️.rs:116`, the two definitions.
- **Memory:** no real change expected.
- **Rebuilds:** 135 packages fewer (and the AI server builds less on a cold machine); changed files 511 → 307, 10-minute slots 135 → 96, hours only 59 → 52.
- **Risk:** low.

### 4. Cheap setting, can be done first: `codegen-units = 64` for this package

- **Change:** `.cargo/config.toml`, at `[profile.dev.package.semio-os-mcp-plugin-runtime]` (the repo already does this for BIM crates to stay within a memory grant).
- **Memory (guess):** 20–40 % lower peak. Could also do nothing; ThinLTO still holds all modules.
- **Rebuilds:** none. **Risk:** low; decoding may get a little slower.

## Measure it cheaply

On one quiet machine with 32 GB, dependencies built once, then only this crate per variant (2.5–4 min each). Extra arguments of `cargo rustc` reach only the last crate, so nothing else is rebuilt. Run it through `repo`; that our compiler wrapper passes these flags is **not tried**.

| Question | Arguments after `cargo rustc -p semio-os-mcp-plugin-runtime --lib --` |
|---|---|
| What is generated, and how much? | `-Zdump-mono-stats=<ticket>/🗑️generated -Zdump-mono-stats-format=json` (sorted by estimated size) |
| Which pass holds the memory? | `-Ztime-passes` (prints RSS per pass) |
| Do 64 units help? | `-Ccodegen-units=64` |
| Is it ThinLTO? | `-Clto=off` |
| Is it the parallel front end? | `-Zthreads=1` |

- `cargo check` generates no code, so it cannot measure any of this.
- For proposal 1: the mono stats of this crate must no longer list `NativeRecordReceiver`, `field_*` or `plan::<`.
- Do not set `RUSTFLAGS`: it replaces the configured flags and rebuilds every package.

## Not checked

- No peak was split by type: that `KernelPollOutput` is most of the 9 GB rests on reading the code.
- Whether a crate with `opt-level` 0 or 1 below already shares some of these instances.
- Which file really changed the cache key on 28 December.
