# Receiver quarantine redesign (2026-12-14)

## Root cause
`quarantineStrandedNativeRootEntriesV1(root)` wrote `<receiver>/m-stranded-<stamp>` inside the receiver directory. `removeEmptyNativeReceiverShellV1` refuses any sibling entry, so the quarantine blocked the receiver it was created for (`native-receiver-has-neither-fixed-dmg-nor`).

## Design
- One declared quarantine home: cache area `quarantine` in the `native` root, directory `<cache>/quarantine` (machine-local `.cache`, never replicated). It is a `tree` area with `managed.owner = "quarantine"` and no `collect`, so no collector ever deletes it and the undeclared-entry sweep (7 days) no longer applies to it. A `repo cache status` row reads "quarantine ... kept by quarantine".
- Budget 128 MiB (reported only, never enforced by deletion). The native root budget rose from 768 MiB to 896 MiB (805306368 to 939524096) because the tree budgets of the root already summed to 752 of 768 MiB.
- The home is derived like the boot ledgers: `nativeQuarantineDirectoryV1(leaseDirectory)` = `dirname(dirname(<cache>/b/c))/quarantine`. The home lies under the same cache root as the receiver, so the move is a same-volume rename.
- `quarantineStrandedNativeRootEntriesV1(root, home, stamp)` moves entries to `<home>/<receiver>-<root>-stranded-<stamp>` (for example `p-m-stranded-7`). The leaf is created without `recursive`, so an existing folder refuses and nothing is overwritten. Nothing is ever left inside the receiver directory, so shell removal and `inspectPersistentReceiver` are never blocked by quarantine artefacts. Unknown siblings still refuse (unchanged).
- The coordinator's hand-moved folder `~/Library/Caches/semio/quarantine/b-p-m-stranded-1795494921082` already sits in this home and is now declared.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🐚️shell/🟦️.ts` (new home function, new signature)
- `.../🧹️cleanup/🎛️command/🟦️.ts` (caller passes `nativeQuarantineDirectoryV1(x.leaseDirectory)`)
- `.../🧹️cleanup/🎛️command/🐚️shell/🧪️tests/🔣️.json` (new language-agnostic fixture, 4 cases) and `.../🧪️tests/🟦️.ts` (drives it, plus a second-stamp case)
- `.../💾️storage/🛂️root-capability/🧪️tests/🚪️entries/🟦️.ts` (new call signature)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json` (area + root budget), `🧬️schema/🔣️.json` and `🟦️.ts` (owner `quarantine`)

## Fixture cases
1. Quarantine target outside the receiver (`p-m-stranded-7`), receiver holds only `m`, shell then removed, quarantine content kept.
2. Read-only unmounted root: quarantined, mode 0555 kept, shell removable.
3. Empty root: no quarantine, no home created.
4. Unknown siblings (`m-stranded-1`, `fixed.dmg.partial`): shell removal refused, entries stay.

## Runs
- `repo test-file` shell tests: 10 pass, 0 fail. root-capability entries: 1 pass. cleanup command tests: 8 pass. cleanup receiver tests: 3 pass.
- Ledger tests (the capacity-ledger-format refusal did not occur; the `repo test-file` route was used, and `repo tools exec --light bun -- test ./<files>` for the reruns): the ledger test file has 15 pass, 1 fail. The failure (`budgets resolve exactly`, expects a ledger area for budget partition `state`) is not caused by this change: no `state` partition area exists in the policy. Law tests: 4 fails (writer `elan: 👴️leutwiler/...` missing, `📍️path/🟦️.ts:7` dynamic segment, `repoCacheDirectory` door regex, native source-write scan hits `.cargo/config.toml:73`, `🏃️process/📖️texts/🔣️.json:439`, `bench/.../🎯️scenarios/🔣️.json:12`). None mention quarantine; the new area's writer file exists and passes the writer check.

## Open
- `repo cache status` still prints the old root budget (768 MiB) and no `quarantine` row: the installed repo implementation snapshot predates the policy edit; it appears after the next implementation promotion. Not verified live.
- The pre-existing ledger/law failures above are open for their owners.
