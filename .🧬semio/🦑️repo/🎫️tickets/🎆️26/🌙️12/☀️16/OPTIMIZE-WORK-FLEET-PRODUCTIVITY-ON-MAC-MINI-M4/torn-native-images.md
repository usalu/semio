# Torn Native build-image state: self-healing instead of refusing

Paths relative to `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/` (S).

## Root causes

1. `ENOENT lstat .../b/o/image.json` (g1-m12, g1-m17): `inspectPersistentReceiver` (S/🧹️cleanup/🎛️command/🟦️.ts) treats a receiver as present when `fixed.dmg` OR `image.json` exists and then reads the receipt unconditionally. A backing without receipt (interrupted birth) therefore died with a raw lstat error. The fixed platform has a retention for this state (`retainFixedUnpublishedBirthV1`) but the persistent-receiver path never reached it.
2. `Exact canonical persistent Native publication required ... /size is required, /format ...` (g1-m16): a receipt written by an older layout fails the current `ImageReceipt` schema; the same function threw a refusal for it for ever.
3. `Original underlying placeholder directory required` (g1-m10, g1-m11): the directory partition anchor `fixed.dir` names the empty placeholder directory by inode. When neither `m` nor `v` is that inode any more (directories replaced after the anchor was written), `observeNativeDirectoryStateV1` throws from `fixedPersistentState` through `nativeImageAttachedV1`. The partition verdict (`decideNativeFixedPartitionV1`) judged only the files, so it said `open` and handed the partition to the strict opener, which refused for ever.

## Fix

- New `S/🧹️cleanup/🎛️command/🩹️torn/` (schema `🧬️schema/🔣️.json`, module `🟦️.ts`, tests `🧪️tests/`): closed facts (receipt valid/absent/invalid, backing file/absent/other, alternate backend backing, attached, mounted, exclusive lease) and `decideNativeTornReceiverV1`: complete pair or empty receiver = `intact`; torn and anything may own it (attached, mounted root, backing of another backend, non-file backing, attachment not provable because the inventory read throws) = `refuse` (old strict refusal stays); torn and unowned without the exclusive lease = `defer`; torn, unowned and exclusive = `retire`. `retireNativeTornReceiverV1` checks the root capability, renames the directory atomically to `torn-<digest>` beside itself, then drops it when it is only plain files and directories on the receiver device, otherwise keeps it retained; bilingual progress line (new keys in `../📖️texts/🔣️.json`).
- `inspectPersistentReceiver` consults it for non-existing-only, non-retirement receivers: `defer` returns `inactive` (the open continues into the writer phase), `retire` returns `absent` so the writer creates the image fresh. Covers causes 1 and 2.
- Cause 3: `placeholder: original|lost` added to the partition facts (`S/🧱️fixed/🌱️birth/🟦️.ts`, schema `PartitionHealCase`); anchor present but placeholder lost gives `rebirth` (the existing retention moves the partition aside under the exclusive writer, existing text "cache partition was not in the current format"). New `nativeDirectoryPlaceholderLostV1` in `S/📁️directory/🟦️.ts` (only the exact placeholder refusal counts as lost; an interrupted swap does not).

## Tests (bun 90987a3a...)

- `S/🧹️cleanup/🎛️command/🩹️torn/🧪️tests/🟦️.ts` + `🔣️.json` (15 vectors, Ajv schema, SQL oracle via bun:sqlite, physical observe/retire incl. retained case): 2 pass.
- `S/🧱️fixed/🧪️tests/🩺️self-heal/🟦️.ts` + `🔣️.json` (3 new vectors, SQL oracle extended, new physical lost-placeholder test using `allocateNativeDirectoryV1`): 4 pass.
- Neighbours (cleanup/command, fixed, directory, platform mount, texts): remaining failures are not from this change. cleanup/command has the same 5 failures with the original file restored (funded-recovered x3, successful-mounted-child, funded-completion); `🧱️fixed/🧪️tests/🔒️existing/published-backing.test.ts` (expects a message other agents' edit changed) and `🧭️dispatch.test.ts` (`openExistingDirectoryPartitionStorageV1` missing in the directory-partition backend, another agent's edit).

## Not done / caveats

- Existing-only readers (`existingOnly`) still refuse torn state by design (read-only observers must not mutate); the next writer open heals it.
- Cause 3 retains the old partition as `birth-<digest>` (existing retention, payload preserved, never deleted); the stray content of `m` goes to `<dir>-stranded-<ms>`. These can hold GBs on a 256 GB mini; no collector for `birth-*`/`*-stranded-*` was added.
- Not verified on a fleet worker; the workers need a promotion of this tree.
