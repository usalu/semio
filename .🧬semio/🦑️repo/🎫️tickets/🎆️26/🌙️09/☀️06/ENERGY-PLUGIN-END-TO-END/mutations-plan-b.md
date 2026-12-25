# If energy-model-mutations is refused again (24 December, plan B)

By reading only: no cargo, no edits in live. `S` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `MU` = `S/🧬️schema/🧬️mutations`, `PR` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile`.

## Recommendation
1. **No source change first:** run again with `JOBS=1` and `GRANT=4500` (both already read by `component-start.sh`). Neither changes a cache key. `GRANT` reserves the memory once, so this crate needs no growth of a small grant. `JOBS=1` leaves one LLVM code generation unit in work at a time, so the real peak should fall; by how much is not known. If the host cannot give 4.5 GB, this does not help.
2. **If that is refused too:** one data row, `{"package":"semio-s-artifact-energy-model-mutations","optLevel":"1"}` in the `wasm` list of the group `runtime` in `PR/📋️constraints/🔣️.json` (the group of `🌎️hub/Cargo.toml`). BIM does the same for several of its large crates (for example `semio-s-artifact-bim-model-values`, `optLevel 1`). Effect on the peak: expected lower, **not measured**. The broker asks by history (`…mutations.peak`, 3999 MB), so the first request after the change may still be as large.
3. **Do not** try to halve the crate tonight. No small cut does it (see a).

## a) What is generated per variant (310 variants)
The aggregate is `MU/🦀️.rs:94-98`, with `dsl::Mutations(retained)`, `ToValue`, `FromValue`, `DslEnum`, `NativeReceive`, `RetireOwned`, `CanonicalJsonTree`, `EnergyNativeTargets`, `EnergyNativeActions`.

| Generated | Where it is compiled | Can it move into the mut-* crates? |
| --- | --- | --- |
| Retained preparation of each leaf (`<Leaf as RetainedMutationLeaf<Snapshot, Aggregate>>::Preparation`: `RowLeafPreparation<L, M, …>`, `SingleLeafPreparation`, `IdentityLeafPreparation`; demand, decide, inverse, close) | here, because `M` is the aggregate | No. The leaf crates are below the aggregate and cannot name it. |
| Retained dispatch: state enum, ~20 matches over all variants, one `RetainedLeafWrapper` per variant (`🗣️dsl/✨️derive/🧳️retained/🦀️.rs`) | here | No, it is the aggregate's own. |
| Store glue (`concrete_mutation_apply_preparation_factory!`) | here, once | No. Once, but it pulls in all of the above. |
| Cold diff and inverse, label, target: `impl<Op> …ColdMutationKind<_, Op> for Leaf` in each `🧊️reference` file | here, one instance per leaf, although `diff` does not use `Op` | Only by rewriting each leaf so the body is a plain function and the generic part a shim. About 310 files. |
| `ToValue`, `FromValue`, `DslEnum`, `NativeReceive`, `RetireOwned`, `CanonicalJsonTree`, targets: match arms that call the leaf | here | No (trait impls on the aggregate). The leaf work is already in the leaf crates, so these are cheap per variant. |
| `ORIGINAL_ACTION_RECEIVERS`: `NativeActionFactory::<Aggregate>::of::<Leaf>()`, a generic receiver with about ten methods per leaf (`MU/🧳️native-singletons/🎯️action/🦀️.rs:41-80`) | here | **Yes, but upward**, into a new crate above the aggregate (there `M` can be named). Used by `✏️editor/🎮️commands/🦀️.rs:938`. |

**The one first cut that is possible without the framework:** the action receivers. It needs a new crate, the derive `EnergyNativeActions` changed to hand its list of leaf types out (an exported macro), and the editor commands crate pointed at the new one. I expect well under half; not measured. It is not a change for tonight.

**What would halve it:** two or more sub-aggregates in their own crates. The `Mutations` derive refuses this: a grouped aggregate may not have `retained` (`🔁️mutations-expansion/🦀️.rs:325`). It is framework work.

## b) Build settings for this package
Arguments of the last recorded compile (unit cache lookups): `opt-level=s`, `linker-plugin-lto`, `codegen-units=16`, `debug-assertions=on`, `-Z share-generics=yes`, no debug info, target `wasm32-wasip2`.

Defined in `PR/🧬️schema/🔣️.json`, settings `prototype-component` (`optLevel s, debug 0, codegenUnits 16, lto thin`), handed to Cargo as `--config`; `[profile.dev]` in `.cargo/config.toml` is inherited. Per package the profile policy admits **only `opt-level` 1, 2 or 3** (`📋️constraints`); it then checks the effective prototype profile exactly (`PR/🟦️.ts:115-123`).

| Setting | Lower peak? | Cache keys that change |
| --- | --- | --- |
| `JOBS=1` | likely | none |
| `GRANT` | no, it only secures the memory | none |
| `opt-level=1` for this package | likely, less LLVM work | this crate and those above it |
| `codegen-units` higher | maybe a little (smaller units) | this crate and above. Not admitted by the policy; a `[profile.dev.package.…]` row in `.cargo/config.toml` as BIM has might pass by inheritance, **not verified** |
| debug info | nothing to gain, already off | |
| `share-generics` | already on; turning it off would raise memory | every wasm unit |
| `lto` off | unknown; cannot be set per package | everything |

A change of the tree also means a new snapshot and so a new lane, which recompiles the plugin side once (blocker g1-m15-452).

## c) Generics compiled twice
There is a cold path and a retained path, and **the component needs both**: the framework requires `ColdMutation` of a plugin's mutation type (`🔌️plugin/🚪️io/🦀️.rs:270` and `:395`, `📡️replication/🎮️mutation/🦀️.rs:203`, time travel, tool machine). There is nothing to put behind a `cfg` without changing those bounds.
- `energy_model_mutation_report_json` (`S/🚪️io/📝️text/🧬️mutations/🦀️.rs`) is public and not generic, so it is compiled, but I found no caller in the editor or viewer. It adds little on top of the cold trait; removing it is not worth a new snapshot.
- `🌉️native-cold` is 19 lines and reuses the cold reference code; it does not double it.

## Not known
The share of each row in the 4 GB. To measure it later: compile the crate once with `-Z print-mono-items` or `-Z time-passes` and count by leaf and trait.
