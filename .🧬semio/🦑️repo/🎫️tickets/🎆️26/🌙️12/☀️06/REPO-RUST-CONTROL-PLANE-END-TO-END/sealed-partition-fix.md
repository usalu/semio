# Sealed partition: "holds no complete snapshot / no kernel" and exit status

## Root cause (reproduced)

`repo cargo --store=shared ... -- test|--no-run` runs on a source snapshot: the front door spawns `bun <snapshotRoot>/.../📜️script.ts` with `SEMIO_WORKSPACE_ROOT` = the snapshot root (`~/.l/<id>/s/repo`), while the modules are loaded from the live tree. `runOwnedBuildInvocationV1` keyed the kernel with `relative(root, kernel.entry)`: `root` was the snapshot root and `entry` the live path, so the key was `../../../../Documents/semio/...⌨️command/🦀️cargo/🟦️.ts`. That key names no entry of the pinned group (the door pinned `🧰️framework/...`), and its store directory hash points nowhere, so the pin looked "incomplete" after the long queue (33 s capture + capacity wait). It was not retention: the store, GC (`collectSealedStoreV1`, budget sweep over the 1.4 GB store), `livePins` and pins of live owners were audited again, every current, previous and pinned group of the live store is complete, and no deleter other than `collectSealedStoreV1` exists.

Reproduced on the pre-fix snapshot: `Internal error: [implementation] The pinned partition of this command holds no kernel for ../../../../Documents/semio/...cargo/🟦️.ts`.

## Fixes

- `⌨️command/🧭️selection/🟦️.ts` `repositoryCommandKernelKeyV1` (a peer's edit, verified here): one key = path below the repository root that owns the module; `🏃️invocation/🟦️.ts` and the trampoline use it.
- `🏛️sealed/📍️establish/🟦️.ts`: the same hole existed in `establishPartitionPinV1` (any direct run of the build script on a snapshot without an inherited pin: workspace route, script route). It keyed door and kernels with `relative(root, ...)`. New `partitionEntryKeysV1()` uses the shared key; `establishPartitionPinV1` uses it.
- `🏛️sealed/🚦️trampoline/🟦️.ts`: the default door entry uses the same key, so door, kernels, establish and lookup agree by construction.

## Exit status

Not reproducible as 0: `repo cargo ...` on the reproduced failure exited 1 (checked as `repo ...; echo $?` without a pipe, a `| tail` reports tail's status). Path audited: `reportBoundaryErrorV1` -> `reportRepoErrorV1(refuseInternalV1(error))` sets `process.exitCode=1`; door main, `📜️script.ts`, kernel `🪪️original`, snapshot door (`spawned` code is passed to `ports.exit`) and the trampoline (`process.exitCode=code`) all keep it; the Rust handoff `execute_handoff` is `exec()` on Unix and returns the child status on Windows. Regression test added.

## Tests

- `🏛️sealed/🧪️tests/🚪️exit/🟦️.ts`: a real child process per partition refusal (`partitionIncomplete`, `partitionKernelMissing`, `pinLost`, `pinAbsent`, `pinDisagrees`) prints the internal-error text and exits 1.
- `🏛️sealed/📍️establish/🧪️tests/🟦️.ts`: entry keys never start with `..`, are repository-relative, and do not change with the working directory.
- With the pinned bun: exit 1 test, establish 4, trampoline 13, retention 9: 27 pass, 0 fail.

## Checks with `echo $?`

`repo stage --help` 0, `repo inputs --help` 0, `repo inputs` 2 (usage), `repo bogusverb` 1, `repo leases status` 0, `repo claim list` 0. `repo show projects` still refuses `neverSealed` with exit 1 (generation issue belongs to the native show/graph stream).

## Open

Pins of owners that died (many waiting agents were reaped while the machine was saturated) are pruned by design. If a missing-files case still appears, `partitionIncomplete` now names the entry; a hard-link lease per pin would be the next defence, but no deleter was found that needs it.
