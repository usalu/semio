# Guest profile function names

## Where the names were lost

The gis core `semio_hub_gis_component.core.wasm` (prototype) has sections 1-11 plus `producers` only: no `name` section. Cause, exactly:

- Cargo profile policy (`🏗️build/🎚️mode/🦀️profile`, Rust `🦀️.rs` render and TS `🟦️.ts` plan) hardcoded `strip = "symbols"` for every component role, prototype and release. rustc maps that to `wasm-ld --strip-all`, which omits the name section at link time. Nothing downstream can bring it back.
- Not the cause in prototype: `stripWasmDebugSectionsV1` (drops only `.debug*` before transpile), the transpile link step (keeps customs), `optimizeComponentCoresV1` (returns null for the non-shipped prototype profile), `wasm-opt = false` in wasm-pack metadata (unrelated crate).
- Later losses in release only: `stripCoreMetadataV1` (drops `name`, `producers`, `sourceMappingURL` of cores above 128 MiB) and wasm-opt `--strip-debug` (cores up to 128 MiB, which also renumbers functions).

## Policy (schema first)

- `profile/🧬️schema/🔣️.json` `PolicyProtocol.strip[role][mode]` now owns the rustc strip level; Rust and TS both read it. Component is `debuginfo` in both modes (names kept, DWARF dropped; prototype was `symbols`, release `symbols`). native/descriptor/browser rows keep today's values.
- `🏷️function-names/🧬️schema/🔣️.json` `Policy.profiles`: prototype `nameSection: keep, sidecar: true`; release `nameSection: strip, sidecar: true`. The shipped release core stays stripped; the sidecar sits next to the core in the module directory and the browser distribution leaves `*.names.json` out.

## Sidecar

`<core>.wasm.names.json`: `{version, core, imported, functions, names:{"<index>":"<demangled name>"}}`. Indices are the module function index space (imports first), exactly the name section's numbering, so `f448565` of the profile is key `448565`. `imported` and `functions` are recorded for the check that a sidecar belongs to a core (`functions` must equal the module's function count).

Emitted by `assembleComponentModuleV1` from the transpiled core (still carrying names) for every core whose final bytes keep its numbering: prototype cores (never optimized) and release cores above 128 MiB (metadata strip only). Release cores up to 128 MiB go through wasm-opt `-Oz`, which renumbers and inlines, so no sidecar is written for them (a stale one would mislead). Demangling: Rust legacy `_ZN..E`, hash segment dropped.

## Profile

`SEMIO_GUEST_PROFILE` lines print `f<index>:<name>=<count>` instead of `f<index>=<count>`. Name source order: sidecar (`SEMIO_GUEST_NAMES=<sidecar>[<path-separator><sidecar>...]`, matched to the running module by function count), then the module's own name section (raw mangled name; parsed only when `SEMIO_GUEST_PROFILE` is set, so normal runs pay nothing), else `f<index>`.

## Files

TS: `🔌️plugin/🌐️browser-bundle/🏗️materialization/🏷️function-names/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🟦️.ts,🧪️tests/names-oracle.py,🧪️tests/🧫️fixtures/🔣️.json}`, `🚀️commands/🟦️.ts` (assemble), `📦️distribution/🟦️.ts` (skip sidecars).
Profile policy: `🏗️build/🎚️mode/🦀️profile/{🧬️schema/🔣️.json,🦀️.rs,🟦️.ts}`, fixtures `🧪️tests/🦀️rust/🧫️fixtures/🔣️.json` (44 prototype component selectors) and `🧪️tests/📥️consumption/🔣️.json` (21 component rows).
Rust (uncompiled): `🧠️interpreter/🧱️core-types-and-module-model/🦀️.rs` (`CoreModule.function_names`), `🔎️binary-decoder-and-module-parser/🦀️.rs` (`read_function_names`), `🏗️instance/▶️invocation/🦀️.rs` (profile: sidecar reader, labels, 2 unit tests over the shared vectors).

## Tests

- Fixture: three handcrafted tiny cores (no name section; imports of function, table, memory and global before defined functions with module-name, function and local subsections; Rust legacy mangled names), written by `names-oracle.py fixtures` into the shared vectors file.
- Oracle: `names-oracle.py` (name-section logic of the scratch `names2.py`, extended with import counting and an independent regex demangler). The bun test re-runs it per case and compares; a second independent check compares raw names with Binaryen (`binaryen.readBinary`). Result: 7 pass, 0 fail (`repo test-file .../🏷️function-names/🧪️tests/🟦️.ts`).
- Profile policy: `🦀️profile/🧪️tests/🟦️.ts` 26 pass; `📥️consumption` 27 pass, 1 fail that predates this change (ENOENT of `🎛️dashboard/🧪️tests/🧭️journeys/.../Cargo.toml`); `🦀️profile-precedence` fails on "a test reached the live repository store" (harness, unrelated). `repo typecheck` of the changed TS files: exit 0. Rust tests (profile policy fixtures, the two new interpreter tests) were not run: no cargo.

## Identity impact

- Every component link changes (names stay in `.component.wasm`): new `wasmSha256`/`wasmBytes` in receipts, new transpile and prepared-image identities, cargo unit cache keys of component profiles (strip flag in the key). Prototype grows by the name section (gis core: expect tens of MB on 189 MB; still far below the 512 MiB prototype bound). Release components also grow before the core strip (bound 1 GiB).
- `INTERPRETER_SOURCE` and `INSTANCE_SOURCE` hash the edited files, so the owned engine identity changes.

## Use

Rebuild the gis component in prototype (the strip change forces the relink), run with `SEMIO_GUEST_PROFILE=1`; for a release-built core add `SEMIO_GUEST_NAMES=<module dir>/semio_hub_gis_component.core.wasm.names.json`.
