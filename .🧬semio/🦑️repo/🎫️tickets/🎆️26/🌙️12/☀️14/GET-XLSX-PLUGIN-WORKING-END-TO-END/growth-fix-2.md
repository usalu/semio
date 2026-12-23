# 🌱️ Growth fix 2: nothing to land; why `semio_framework_value_persistent` has two binaries (2026-12-22, ~21:00)

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `S` = `L/🏗️build/⌨️command/🦀️cargo/🛤️session`, `U` = `L/⚡️caching/🦀️cargo/🗃️unit-cache`, lane = `.cache/b/r/m/u/l/p08eb1`.

## 1. The live tree already fixes the grant fault (verified from source)

`S/🛡️scheduler/🦀️.rs` keeps the broker together with its booking `(grant id, memory MB)` and drops and restarts it when a managed run arrives with another booking. The chain:

1. `drive_with_owned` (`S/🪝️hooks/🦀️.rs`) runs each round through the tool admission again; the `Launch` session stays installed.
2. Before `arguments.configure` puts the launch on the session, the admission writes the grant of *this* run into the Cargo command: `granted.prepare_child` (`…/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`, `owned`) → `CommandScope::prepare` (`🌡️host-capacity/🎫️gate/🧒️child/🦀️.rs`, `grantEnvironment`). The inherited-grant and release paths go through `run_configured_observed`, which calls `prepare` first as well.
3. `attach_scheduler` (`S/🦀️.rs`) reads that variable from the child and passes `(grant, memory_megabytes)` to `scheduler::prepare`.
4. A new broker has a new allowance, new growth wiring (`growth_of(child)`, new parent id), new `Account` books and an empty `owned_port`.

This covers all four parts of `Z/growth-fix` (allowance, growth parent, owned port, books per grant). Its `regrant` is obsolete: **do not land `Z/growth-fix`**. No `Z/growth-fix-2` was made.

Laws already in the tree: `S/🧪️tests/scheduler.json` (`rerun-under-a-new-grant`, `rerun-under-a-regranted-allowance`, …), read by the Rust law in `S/🛡️scheduler/🦀️.rs` and by `S/🧪️tests/🛡️scheduler.test.ts`.

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- test "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🧪️tests/🛡️scheduler.test.ts"
```

Run: 1 pass, 0 fail. The Rust law `broker_and_wrapper_must_be_ready_before_managed_cargo_can_start` was not run (no Cargo).

Not shown by a run: the merged law logs after 14:01 contain no run-again, so the restart has not been seen live. `~/.local/bin/repo` is dated 13:07, older than the change (14:01); a launch on that binary still has the fault and needs the outer-grant workaround.

Small leftover of the same kind, not the reported fault: the token grower (`grow_tokens`, started once while `self.grower.is_none()`) keeps the `booked` job count of the first round.

## 2. What the next tooling build rebuilds

Nothing to land, so this is about the change that is already live. It alters no rustc argument, environment or output: rustc units in the store stay valid. It rebuilds the repo tooling (the crate with `⌨️command/🦀️cargo` and what links it, the `repo` binary). Build-script *run* keys contain the wrapper file name with its content hash, so build scripts run again (taken from `slow-reruns.md`, not re-checked).

## 3. Two binaries of `semio_framework_value_persistent` (verified)

Not non-determinism, not path remapping, not two lanes. **Two different Cargo units in one lane and one build get the same canonical name.**

| Cargo unit | reached from `semio_os_spr` through | store key | crate hash |
|---|---|---|---|
| `56725297965bb68d` | `os_kernel_dsl_derive` (derive crate) → `…_expand` → `framework_value` → persistent | `42e172af…` | `4b3a8b20…` |
| `83d74fbeca45d539` | `framework_value` → persistent | `02245d4f…` | `326e4a55…` |

- Both have no features of their own, but their dependency trees differ: `serde` with/without `alloc`, `serde_core` likewise, `serde_json` with/without `float_roundtrip`, `memchr` with/without `default` (lane fingerprints).
- Both out directories hold `libsemio_framework_value_persistent-de097bcb2ee86711.rmeta` with different bytes (`.semio-deps`, `.semio-key` beside them).
- Cause: `slotMetadataV1` (`U/🛰️fleet/🪪️identity/🟦️.ts`) strips the digest of every `--extern` (`.replace(/=#.*$/su,"")`), so units that differ only in *which* dependency builds they link get the same `-C metadata` and `-C extra-filename`.
- Both directories are in the closure of `os_spr` and `framework_schema` (fingerprint walk). `dependencyFilesV1` (`U/🔭️interface/🟦️.ts`) keys libraries by `<name>-<suffix>`, first directory wins. It picks `4b3a…`, the unit was compiled against `326e…`, the restore is rejected, the unit is compiled and published, and the next restore is rejected again.
- All 110 rejection events naming this crate in `x/p08eb1.jsonl` (58 dependents, count grows with the log) are this one pair. The same-id-different-hash pattern holds for 36 workspace dependencies of the two units.

### Proposed fix

Make the canonical identity distinguish what Cargo distinguishes, without using content (an edit must not rename a unit):

1. `.semio-deps` gets the unit's own canonical suffix (`unit`); it already travels with the unit in the store. Proc-macro libraries need the same.
2. `slotMetadataV1` replaces each `--extern name=#<sha>` by `name=<unit of that extern>` instead of `name`; externs without one (std) stay `name`. Feature differences then propagate from `serde` upwards.
3. Raise `key.outputDeterminism.version`: identity arguments are not part of the key, so old entries with colliding names would otherwise still be served.
4. Laws first: language-neutral vectors "same command line, other extern unit → other metadata; same extern unit, other extern bytes → same metadata", an independent Python model, and a Cargo law with a derive crate and a library that share a dependency under different features: the second run in a wiped lane restores without `incomplete`.

Cost: one full recompile of local units (step 3), so land it between large builds.

Without invalidation, but only a workaround: keep all candidates per id in `dependencyFilesV1` and accept the closure when one of them has the recorded hash. It leaves two different crates with one stable crate id in a closure (I infer that rustc would refuse to load both into one crate), so I do not recommend it.

## Read only

No source, stage, store or lane was changed. Only this file was written; the TypeScript law run left its usual run log in `.cache/f/runs`.
