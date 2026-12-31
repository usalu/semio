# 🧹️ What was set aside goes first (31 December)

Stage: `~/.local/share/semio/what-was-set-aside-goes-first-stage`, sum `2de343338c7c32a6a8cb61ecee248e103f3c723f436ba60c5b43c1867c6f12ff` (7 files).
Check-only stage for the red side: `what-was-set-aside-goes-first-red-CHECK-ONLY-stage`, sum `38599b822f7127da9332cde27768190fcfea36c9ddfcb8ccf01a74a8145a02a3`. Never land it.
Nothing landed. Nothing was installed. The script that built both stages from live is `what-was-set-aside-goes-first-compose.py` beside this page.

## The reading of the code (read)
The three points were right.
- The plan sorted by size only.
- An unreadable lease directory kept everything, leftovers too, in the plan and in `safe()`.
- The order of the steps is the `tier` number. `meshCollectV1` sorts by it. `repository-partitions` was 11 and `rust-contents` 12.

One addition. The size count used the short time limit (5 s) for an item it expected to keep. A leftover with unreadable leases now gets the long one (30 s).

## What changed
All paths are below `🕸️mesh`.
- `🚨️emergency/🟨️.mjs`: leftovers (`retained`) come first, each group largest first. A leftover that is not mounted needs no lease answer, in the plan, in the size count and in `safe()`. One small rule says so: `emergencyUnnamedV1`. A lease that is read and names it still keeps it. Holders, open files, mounts, attached images and identity are as before.
- `🟨️.mjs`: `rust-contents` is tier 11, `repository-partitions` tier 12. No other code uses the numbers except the reason `repository-held`, which covers both.
- `🧬️schema/🔣️.json`: only the description of the emergency rows (order), both places of the same sentence.
- Tests: fixture, TypeScript test, Python oracle of `🚨️emergency`, and the expected order in the `🧽️reclaim` test.

The one hour of `retained-births` is unchanged.

## What this means for a round (read, and tried in temporary folders)
- Idle lanes reach the target: `repository-partitions` is not started. Then a leftover also stays in this round. `retained-births` takes it after its hour.
- Idle lanes reach the floor but not the target: the emergency step does nothing, as before for any step below its floor.
- With unreadable leases `rust-contents` removes nothing (unchanged). Partitions stay. Only the leftover goes.

## Tests (measured, in protected copies, bun 1.4.2)
| Test file | Stage | Red (live program) |
|---|---|---|
| `🚨️emergency/🧪️tests/🟦️.ts` (25) | 20 pass, 5 fail | 15 pass, 10 fail |
| `🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts` (20) | 20 pass | 19 pass, 1 fail (order) |
| `fleet-collect/🧱️repository-partitions/🧪️tests/🟦️.ts` (4) | 4 pass | 4 pass |

**The 5 failures are old.** The unchanged live test on the unchanged live program fails the same 5 (16 pass, 5 fail of 21):
1. a still mounted volume is set aside under the self-heal sibling name ...
2. a mounted volume that unmounts and whose image helper ends is removed at once ...
3. a retired sibling that is still mounted is released like a set-aside partition ...
4. below the critical floor repository work that blocks a partition is ended ...
5. below the critical floor repository work that only has its working directory in a mounted volume is ended ...

Inferred, not proven: the tests are older than the safety re-checks. Their stand-in mounts and open files do not change after an unmount or an ended process, and number 1 still expects a move although the program now leaves a volume in place when it cannot release it. I did not change them. The waiting mesh 42 rewrites this file.

Red for the right reason:
- Fixture: 26 plan cases, live's plan differs on 4 (three new, and the old mounted-sibling case whose order changed). The other 4 new cases are guards; they hold on live too.
- Oracle on live's program: one line, the order of steps.
- New tests: the round with a leftover and a larger partition, the round with unreadable leases, and the order test fail on live. The open-file, mount and identity test is a guard and passes on live.
- The order test stops on live at the declared order. With that line taken out it still fails: live ran `repository-partitions` and no `rust-contents` step.

## Official runs and reach
- Queued with `light-keeper.py add`: the stage with 3 test files, the red stage with 2. Both say `waits` (line paused). Expect the 5 old failures.
- Reach: **STOP**. native 1 (the schema file, which native repo includes), worktree 3 (the two `.mjs` and the schema). Rust, contract: 0. Graph version does not move.
- The native entry comes only from the changed description. Dropping the schema file from the stage removes it; the description then says the wrong order.
- g1-m08 holds an unsent `🕸️mesh/🟨️.mjs` (30 December, 05:27). Look before landing.
- Bases equal live at the end of the work.

## Waiting mesh versions
- `mesh-42-stage` (waits for the user; its bases for these files equal live): changes all 7 files of this stage, also the lines of the plan. It does not do any of the three points. Whoever lands second must join by hand.
- Read in mesh 42: the emergency step takes a leftover only if `retained-births` would remove it (24 hours, or a mark of the emergency for `rust` and others, which goes at once). The new rules then apply to those.
- `mesh-reads-large-files-stage` (mesh 43): old bases for `🟨️.mjs` and schema.

## How it gets onto a machine (read, not tried)
- The clean-up does not run from the worktree. It runs from installed copies: `mesh.mjs` with its companions in the mesh directory (verb `collect`), and the sealed `gate/` of the boot program (`freeDiskInBackgroundV1`).
- Both are standing programs of the account. Installing them needs the user's yes.
- **Landing may not wait for that yes.** The gate version stays 41 (42 and 43 are taken by waiting stages). A running helper with 41 may write the new text at its next provisioning round. The boot program puts its sealed copy back over a differing text of the same version until it refreshes from the tree itself. Which of the two wins on a given machine is not tried. Decide this before landing.

## Not run, not verified
- No typecheck. No official run yet. No real clean-up, no dry run.
- macOS only; not Windows or Linux.
- The test files' own kernel guard was not active, because the copy already ran under `no-write-to-live.sh`. Their guard on started commands was.
- Why the lease directory was unreadable at 13:21. One way in the code: `.cache/b/l/image.json` exists without its mounted data. Not looked at on the hub.

## For the release list
**What was set aside goes first** (31 December). Stage `what-was-set-aside-goes-first-stage`, sum `2de34333…12ff`. The emergency clean-up finishes its set-aside leftovers before any partition or tree, takes a leftover that is not mounted although the lease directory cannot be read, and takes idle Rust lanes before a whole partition. Measured cause: 12.5 GiB lay for two hours on the hub while the fleet stood for lack of 4 GiB. It changes installed mesh programs: needs the user's yes, and may reach machines through a running helper (same gate version 41; not tried). Reach STOP (worktree 3, native 1 from a description). Overlaps every file with `mesh-42-stage`: join by hand. g1-m08 holds an unsent `🟨️.mjs`. Five older tests of the emergency file are red on live and stay red.
