# Commit 934560b5ec9 (14 Dec 01:38): the 393 files, and the cause / Ursache

Read-only; no patch, nothing restored / nichts wiederhergestellt. Script: `lost-95907161/neighbour.py <commit> <out>`.

## Automatic sorting
| Step | Files |
| --- | --- |
| returned to an older blob | 857 |
| changed again since | 464 |
| still those bytes today | 393 |
| difference only formatting, or no significant line | 176 |
| **newer content had already existed before the restored one** (12 Dec `31ba7e90684` was the stale write and 14 Dec repaired it) | 186 |
| left: the 12 Dec content was new and is gone | 31 (10 production, 21 test) |

## Left, by damage
| # | What | Files | Today | Verdict |
| --- | --- | --- | --- | --- |
| 1 | Registrations are identified by explicit id, never by function address | `🏪️store/📦️codec/🦀️.rs`, `📦️codec/📥️lifted/🚪️io/🦀️.rs`, `🚪️io/📤️serialization/📦️owned/🦀️.rs`, `🔀️post-turn-relay/🏠️native/🗂️origin-registry.rs`, `📇️registry/🧬️contract/🏗️assembly/🦀️.rs`, tests in `store bin-04` and `dsl/idiom` | `std::ptr::fn_addr_eq` is still compared; no other code states or applies the rule in these files | lost; worth restoring (function addresses are not stable identities in Rust) |
| 2 | Typed operations publish their ephemeral writes as one unit (`publish_mounted_typed_ephemeral_unit`) | `🧾️typed-operations/…/🏃️mounted-run-and-pump/🦀️.rs`, test `app-typed-command-full-operation` | the unit kind is still declared in the cancellation census; nothing publishes it; only a test helper `publish_ephemeral` exists | lost, unless ephemeral writes now travel another way: needs the plugin owner |
| 3 | `decision_item_demand` of the retained relationship mutation | `📕️xlsx/…/🧳️retained-relationship/relationship-preparation.rs` | absent | unsure, small |
| 4 | `state: ok/warning/blocked` on three World3d scene types | `🌐️World3dHost/🔭️scene-schema/🟦️.ts` | absent | unsure (types only) |
| 5 | clipboard metadata imports, spawned-session hook argument | `drawing/…/📋️clipboard/…`, `🏛️ShellHost/🛫️spawned-session` | absent; the hook does not take the argument today | follows its callee, leave |
| 6 | release-job, component-receipt, cache and build tests (16 files, 1–30 lines) | `🧪️tests` | absent | judge with their sources; `release-jobs` (30 lines) first |

The other 72 production files of this group were repairs, not losses.

## Cause
1. **Git did not write anything old.** The commits are the archivist's snapshots of the replicated tree: whatever the fleet head was at that moment. They carry no machine.
2. **The writer is the shared-worktree replica**, last writer wins. Recorded in the tickets (the journals are on g1-server's store, not on this machine, so I could not attribute single files myself):
   - **restored or old tree published after a replica (re)start** with fresh file stamps: g1-m07, 16 Dec 07:45–07:49, 876 files, including the old farm `deriver` (patch 7) and the boot program (`replica-stale-overwrite.md`, hypothesis d);
   - **mass publish of an older tree**: g1-m01, 16 Dec 23:18–23:21, 1,017 puts (`lost-sources.md`, `m01-burst.md`); its recorded bytes do not equal the commit's bytes, so it was partly written over again before 04:24;
   - **whole-file write from a stale read** by an agent: the watchdog revert, 16 Dec 15:20 (hypothesis b);
   - **blind re-puts** (`base null`): g1-m04, 20 Dec (`lost-sources.md`, `m04-early-overwrites.md`).
3. For 12 Dec (`31ba7e90684`) and the WFC files of 15 Dec I found **no record** of time or machine.
4. A second kind, not the replica: `a4148354808` (17 Dec 21:11) dropped the uploader's `parent`/`clock` behaviour while adding image custody, a rewrite on top of code that the previous snapshot had partly written back.

## Is it prevented now?
| Way | State |
| --- | --- |
| old tree after a restart or restore | rule added 17 Dec (`watching_ms`, `mark_resumed`); present in the engine today |
| repo tooling writing from a stale plan | guarded (expected digests) |
| **agent or editor writing a whole file from an old read** | **open**: the replica cannot see it; needs a compare-before-write at the writer. Instruction only |
| losses that reach a commit | **open**: nothing compares a snapshot with the history. Proposal: the archivist's commit step runs `neighbour.py`'s test (files returning to an earlier blob) and refuses or lists them when more than a few files do |

## Follow-up (22 Dec)

**No. 1:** patch `lost-95907161/patches/8-identity-by-id.patch` (15 files; `git apply --check` passes; not compiled, not run). It is larger than row 1 above: the 12 Dec change also covered `io-mechanism`, the sqlite snapshot codec, the lifted inference service, the executable identity and the serializer factory ids of draw and puzzle. `fn_addr_eq` is used in about 40 further files that this change never touched; not judged.

**No. 3:** correction: 18 test files, not 16 (release-jobs first; lines lost in brackets). All under the newer content of `31ba7e90684`.

- `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🕸️node-gate/🚀️release-jobs/🧪️tests/🟦️.ts` (33)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧠️memory/🧪️tests/🟦️.ts` (2)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/🧪️tests/🟦️.ts` (2)
- `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🧪️tests/🔒️attempt/🟦️.ts` (1)
- `🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🧪️tests/🎯️errno-consensus/🟦️.ts` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️authority/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📈️fill/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔖️revision/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🧩️field/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🦀️root-config/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🎰️slots/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🧪️tests/🟦️.ts` (1)

## No. 2: note for the plugin's owner

Typed operations had a unit of their own for ephemeral writes (`publish_mounted_typed_ephemeral_unit`, `mounted_typed_ephemeral_writes_are_next` in `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs` at `31ba7e90684`, called from the run loop). Both are gone since `934560b5ec9`.

Today ephemeral writes are published **inside the completion unit** instead: `…/📬️publication/📬️typed-operation-unit/🦀️.rs` from line 335 pops one presence, transient or window-transient mutation per call, then re-queues on rejection. So the writes are not lost. What is left over:

- `TypedOperationUnitKind::Ephemeral` is still declared (`♻️cancellation/🧮️census/🦀️.rs:53,73`) and I found nothing that produces it.
- The 12 Dec law `the_ephemeral_write_unit_is_one_ordered_bounded_pageless_unit` (`🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs`) is gone.

Owner's decision: keep today's shape and delete the unused kind, or bring the separate unit and its law back. This corrects row 2 above, which called it lost.
