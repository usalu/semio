# 🗒️ Sealed publication: left for later (28 December)

Not in `sealed-publication-holds-only-while-working-stage`.

## a. Light commands run the old tools and build behind, only for commands that merely read

Removed from the stage: it also covered `land`, `typecheck`, `test-file`, `test-rust` and `stage`, which must not run on tools older than four hours without saying so (a landing or a test result from old tools is worse than a wait).

The removed text is beside this note in `sealed-light-commands.patch` (against the stage as frozen, with its tests). It does this: under the explicit promotion rule, a command that `sealedLightCommandV1` calls light and that would promote in the foreground, with a usable pointer (loader readable), answers `refresh` with `behind`, and the group worker builds the same entries. Unchanged: `current` commands, `SEMIO_REPO_SEAL=promote`, a restart after a moved format stamp, no usable snapshot.

For later, restrict it to reading commands: the `fleet` read verbs, `leases`, `capacity status`, `scheduler status`, help. That needs a list of its own; `door.light` is too wide.

Open: a plan without kernels starts no background build. The group worker may also publish a kernel that changed and is not yet quiet, which can push an older state out sooner under `keepPrevious: 2`.

## b. `SealedPolicyV1` derived from the policy JSON

`🏛️sealed/🟦️.ts` declares the type by hand beside `🔣️.json` and `🧬️schema/🔣️.json`. Three new policy fields passed every test and failed the type check.

## c. The label of a grown grant

The label is fixed when the grant is requested, so a grown freshness check cannot be renamed to "tooling publication" without a change in `🌡️host-capacity`. It reads "tooling freshness check or publication".

## d. `keepPrevious: 2` counts by number

The store keeps the two states before the current one, whatever their age and whether their content exists anywhere else. Somebody's only copy of work can lie in there (g1-m03).

## Two weaknesses of the tool build seen on 28 December (older than the stages; noted, not worked on)

Lines are of the live files under `🏛️sealed/`.

1. **Held-back text beside new neighbours.** A live file that cannot be compiled is replaced by its last proven text (`📤️promotion/🟦️.ts:626`, `📤️promotion/🛟️last-proven/🟦️.ts:11`) while the files around it are taken new. When an export was added in the same change, the result can never load (05:37 to 05:52, `describeHostHolderCommandV1`). Better: hold back every file that changed together, or wait.
2. **A long build keeps the reading of its start.** One read generation serves all parts (`🚦️trampoline/🧲️group/🟦️.ts:50`, `🚦️trampoline/🟦️.ts:209`, `✅️verification/🏃️promote/🟦️.ts:45`), so a build goes on with what it read although the live tree was repaired meanwhile. It should look before each part whether its reading is still worth going on with.
