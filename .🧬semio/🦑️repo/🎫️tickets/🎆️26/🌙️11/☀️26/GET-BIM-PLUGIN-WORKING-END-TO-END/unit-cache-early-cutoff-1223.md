# Unit cache: why a low framework change rebuilds everything above it (1223)

Read-only finding. Nothing was changed. Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`.

## Cause
The interface identity (`🔭️interface`) is built for `check` units only. Code units, which is every library unit of a component or wasm build, are refused:

1. `interfaceEligibilityV1` allows `emit` = `metadata`, `dep-info` only (`🔭️interface/🧬️schema/🔣️.json`, `unit.emitAllowed`). Cargo build units emit `link`, so they get `emits-other`. This is deliberate and unfinished: `🔭️interface/🧪️tests/🟦️.ts:101` says a code unit "does not qualify before the key is wired to the exports digest".
2. A second refusal is behind it: `unit.codegenRefused` contains `lto`, which also matches `-C lto=off`. 2500 of 2773 logged library lookups carry `lto=off`. Fixing only (1) would still refuse them.
3. `📜️core.ts` (`run`, the extern loop) reads an identity only if the consumer is `metadataOnly`.

The docstring of `interfaceEligibilityV1` already says `build` units qualify. The code does not do that yet.

Evidence in the store: 134 `*.semio-iface` sidecars in the lanes, all with `sha256`, `svh`, `version` only, none with `identity`. They come from `currentHashV1` (restore checks). Sidecars are never outputs of a cache entry, so "0 of 6224 entries have one" (my earlier message) proves nothing; the conclusion (no early cutoff) holds for the reasons above.

## What is already there
`exportsDigestV1`, `unitExportsV1`, the `exports` input of `settleUnitInterfaceV1`, `rebaseRestoredUnitV1`, the canary (1 in 32) with its off switch, and test pipelines in `code` mode.

## Clean fix (not done)
1. Policy, schema first: add `link` to `emitAllowed`; refuse `lto` only for enabling values (`off`, `n`, `no`, `false` are allowed, a bare `-C lto` stays refused).
2. `📜️core.ts`, `settle`: pass `exports: unitExportsV1(outputs, read)`. `null` (unreadable symbol table) already gives no identity.
3. `📜️core.ts`, extern loop: also use identities when the consumer is a library build unit. Final link units (bin, cdylib, staticlib) keep keying by bytes.
4. Restore of an interface-keyed code unit: rebase its metadata and check that the old object code links against the rebuilt dependency (what the exports digest is for).
5. Tests first: change line 101; language-agnostic vectors for eligibility (`lto` values, `link`); real `rustc` pipelines where the oracle is a fresh compile and link: private body edit (dependant restored), generic or inline body edit, added `pub` item and changed symbol set (dependant rebuilt).

## What it would and would not save
It helps edits inside function bodies that dependants cannot observe and that keep the exported symbols. It does not help added or changed public items, generic or inline bodies, or bodies that hold closures or definitions. `view-copy-1223` adds a `pub fn` in `manifest/view-model` and methods in generic impls of `value/retained-clone`, so it would most likely rebuild the same units even with the fix. The share of real framework edits that are body-only has not been measured; measure it before spending the effort.

# Second finding: every new run of a lane redoes about 238 crates and their dependants

Read-only finding, nothing changed in the source.

- `SEMIO_COMPILER_RESOURCE_ROOT` has the same value in every run of a lane: `<lane build directory>/semio-compiler-resources` (`🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:1459`). In run 128: `~/.l/3f08/x/p-16c1dec9/m/u/l/p63000e/semio-compiler-resources`, for cargo and rustc alike. No symlink or script change can make it "more equal".
- Two derive crates read it with `proc_macro::tracked::env_var` (for example `🌱️value/✨️derive/🚪️io/📝️text/📸️snapshot/🦀️.rs:20`). That lists it as an input of every crate that uses the derive (238 crate names in the store).
- The unit cache ignores the variable on purpose (`unit-cache/🧬️schema/🔣️.json`, `environmentIgnored`), and the dep-info files in the lane carry `# env-dep:SEMIO_COMPILER_RESOURCE_ROOT` without a value, which cargo reads as "was unset". The next run has it set, so cargo calls those crates stale and rebuilds their dependants.
- Normally the cache then restores them, which costs minutes. It costs a full compile when one of them comes out with other bytes than last time: in run 128, `semio_os_store_durable_group_wire` (same key, rlib `de2d2d…` until 09:03, `927c31…` from 09:04), and every dependant missed. Why its bytes changed is not known.
- The value is not compiled into the output: it only names the directory the macro writes its `observation.json` into (`📥️resources/🧮️compiler/🦀️.rs`, `with_compiler_resources_v1`). No `env!` or `option_env!` reads it.

Clean fix: the derives read it with `std::env::var`, which cargo does not track, and the `environmentIgnored` entry with its special case goes away. Test first: build a crate with such a derive twice in one lane with a restore in between, and expect every unit fresh the second time.

## Third finding (23 Dec, 09:00-09:50): units that can never hit, and a unit whose bytes differ under one key

**Fault 1, every component build in the fleet.** A unit whose sources read `SEMIO_COMPILER_RESOURCE_ROOT` (244 of the units of the BIM component, 241 of them registry packages) gets an entry with `environment: [{"name":"SEMIO_COMPILER_RESOURCE_ROOT","value":null}]`: the variable is in `environmentIgnored`, so it is left out of the inputs and its value out of the dep-info. The lookup still compares every recorded row with the real environment (`💾️store/🟦️.ts`, `lookupUnitV1`, the `changed-environment` test). Where the variable is set, such an entry can miss although nothing changed, and the unit is compiled again in every run. Seen for `semio_os_store_durable_group_wire` and `semio_plugin_decl_views` in every run since 09:00.

**Fault 2, determinism.** The same key can give other bytes. `semio_os_store_durable_group_wire`, key `a143fd748fe2…`: rlib `de2d2d4ddc7e…` (07:50, 09:00, 09:03), then `927c311b6117…` (09:04 onwards). `semio_plugin_decl_views`, key `d7f06c4a6301…`: rlib `701ccdf233db…` (09:14, 09:36), then `8d759b7b13e7…` (09:37). In both, rlib and rmeta differ in exactly 16 bytes, the crate hash after the target triple in the metadata header; size, dependencies, environment and slot are equal. Cause unknown. Because every dependant records the crate hash, one such recompile rebuilds everything above it (about 390 units here, twice).

The entry folder keeps a limited number of variants and drops the oldest on publish, so repeated recompiles also push out the variant the dependants were built against (07:50 and 09:00 were gone by 09:48; only 09:03 was left).

**Clean fix (live, not applied).** Keep one statement of what is an input: either the variable is recorded with its root-neutral value and is part of the key, or it is in `environmentIgnored` and is then neither recorded in entries nor compared on lookup. The second fits: the value is in no output. Also use `std::env::var` in the two derives (see "Second finding"), so cargo does not track the variable either. For fault 2: on publish, a second output set under an existing key is a determinism fault; report it and keep the first variant.

**Workaround in use (sealed tooling only).** `tooling-from-snapshot.ts` skips exactly this one variable in the environment comparison, at run time and in the sealed wrapper copy. Checked without cargo with `unit-lookup-check.ts` (the real lookup on a copy of the entry index): of 1182 units of run 123, 1163 hit with that run's bytes, 15 are build script runs (cached elsewhere), 4 (`serde`, `serde_core`) miss only in the check because their generated `private.rs` is in OUT_DIR. The `927c` entries of the wire unit were moved (not deleted) to `m/u/aside-1223-durable-group-wire/`, list in `list.txt`.
