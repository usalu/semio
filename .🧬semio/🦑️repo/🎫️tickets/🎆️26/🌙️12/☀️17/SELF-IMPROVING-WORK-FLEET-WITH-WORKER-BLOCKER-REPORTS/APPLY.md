# 🧩️ APPLY: content-addressed sealed state (round 11, batch after the install)

Status in one sentence: **Stage 0 is built and tested (additive, new folder only); Stage 1, the cut-over of every reader of the snapshot text, is NOT built** and cannot be split: while it is half applied the loader, the trampoline, the fallback and the compiler lane would disagree on the format and every `repo` command on every machine would stop. Land Stage 1 in one go while the fleet is quiet. Nothing here is in the tree; drafts live in `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/draft/🌳️state/`.

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. "live sha" = first 12 hex of the sha256 of the file in the worktree at 12-20 21:3x.

## Stage 0: additive, two steps, no behaviour change, no Rust

| Step | Files (new, no live sha) | Notes |
| --- | --- | --- |
| 0.1 | `🏛️sealed/🌳️state/🧬️schema/🔣️.json`, `🏛️sealed/🌳️state/🟦️.ts` | schema first, then the module that reads it. Not included by Rust. |
| 0.2 | `🏛️sealed/🌳️state/🐍️.py`, `🏛️sealed/🌳️state/🧪️tests/vectors.json`, `🏛️sealed/🌳️state/🟦️.test.ts` | oracle and tests (11 tests, 129 expects). Run: `bun test --timeout 200000 ./<path>/🟦️.test.ts`. |
Rollback: delete the folder; nothing imports it.

## Stage 1: cut-over, one go (NOT built; inventory with live shas)

Order inside the batch: schema, writer/reader module, closure type and loaders, sealed store and promoter, trampoline and fallback, readers, then tests. Every file below reads or writes the snapshot text (`files[].base64`) or its digest today.

| File | live sha | Rust / included by Rust |
| --- | --- | --- |
| 📥️source/🔏️closure/🧬️schema/🔣️.json | f1474f4d545d | |
| 📥️source/🔏️closure/🟦️.ts | 9dbad7650e26 | |
| 📥️source/🔏️closure/🍞️bun/🟦️.ts | e3c08377d517 | |
| 📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs | 77e4e049c74b | |
| 📥️source/🔏️closure/🍞️bun/🚰️stream/🟦️.ts | 94a904bcb4ae | |
| 📥️source/🔏️closure/🍞️bun/📜️file/🟦️.ts | 7cff760cc525 | |
| 📥️source/🔏️closure/🟢️node/🟨️.mjs | fd725976024c | |
| 📥️source/🔏️closure/🏗️compiler/🟦️.ts | cfcdac5541c1 | |
| 📥️source/🔏️closure/🧱️materialization/🟦️.ts | 3f898a6827e6 | |
| 📥️source/🔏️closure/🧱️materialization/🦀️.rs | fc23d860f077 | **Rust** |
| 📥️source/🔏️closure/🚪️command/🟦️.ts, 🏃️execute/🟦️.ts, 🔌️runtime/🟦️.ts | 4992f56f2747, f0f9ffb6fceb, fa4f9fcdb0d8 | |
| 📥️source/🔏️closure/📏️capacity/🟦️.ts | 6a9a815d51b8 | |
| 🏛️sealed/🟦️.ts | 3dfeb723d319 | |
| 🏛️sealed/🔣️.json | 9bc6c46e8620 | **included by Rust** (`repo-cli/🚪️entrypoint/🦀️.rs`) |
| 🏛️sealed/📤️promotion/🟦️.ts (+ 🛟️last-proven/🟦️.ts) | 643559b076aa, 2120382638fe | |
| 🏛️sealed/🔁️promoter/🟦️.ts | 6d23520148a6 | |
| 🏛️sealed/🚦️trampoline/🟦️.ts, 📟️refresh.ts, 🎫️admission/🟦️.ts, 🚀️launch/🟦️.ts | 1798f28697dc, 2f05ac8363cb, a17db515b76e, 18108a6939ba | |
| 🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs | b8e91fa84adb | |
| 🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts | 0810cf4645bc | |
| 🏛️sealed/✅️verification/🏃️promote/🟦️.ts | 119e6b4ff38f | |
| 🏛️sealed/🔀️partition/📌️retention/🟦️.ts | 20ae96ad049f | |
| 🏛️sealed/📥️execution/🟦️.ts | e70a6a6cce52 | |
| 🚢️fleet-status/📥️readers/🏛️sealed/🦀️.rs | b6e61027226d | **Rust** |
| 🌐️remote-execution/🛰️sidecar/🚦️ready/🪂️sealed-fallback/🟦️.ts | ff86d68d3dcb | |
| 🏡️resident/🏗️composition/🟨️.mjs | 2a0c6ebf7c96 | |
| 👁️observation/🟨️.mjs | f8b550b47144 | |
| 🏥️compile-health/🏃️round/🟦️.ts, 🚪️door/🟦️.ts, 🧭️invocation/🔄️reload/🟦️.ts, 🦀️test-rust/📸️retained/🚚️transport/🧊️partition.ts | 4dd309a7621a, 88d2e35d6b8c, e77e0a3acca5, 18239f16915f | |

Also found by search but not yet read: `../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️snapshot/*`, `../🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🦀️.rs`, `🛰️serve/🥾️supervisor/📓️journal/🛑️intent/🦀️.rs`, `../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs` (Rust), and about 40 test files. This is why the batch is one go and why it needs the Rust rebuild: at least `🧱️materialization/🦀️.rs`, `🏛️sealed/🦀️.rs` (fleet-status reader), `🏛️sealed/🔣️.json`.

Rollback of Stage 1: restore the files above to the live shas (the replica holds the old versions: `path-history.py`); delete `.🧬semio/🦑️repo/⚡️cache/state` (new store). The old `implementation/` store is not touched by the new code until the first new state is committed and its door booted, and is collected only after that, so a rollback finds the old snapshots as they were.

## First start after landing (no reader for the old format)

- The new trampoline looks only at the new store (`state/`). It has no pointer, so it promotes from the live tree: the same path as a store without snapshot today. Cold, with one pass and shared contents, it writes about 65 MB once instead of about 507 MB. On this machine the first command is slow (minutes under load) but runs; a blocked tree ends with exit 75 exactly as an empty store does today.
- A worker must never be left without a sound snapshot: land it only after the install flight published a green generation built from the new code (g1-m14 publishes), so the worker adopts a ready state from the fleet store instead of promoting; otherwise run `SEMIO_REPO_SEAL=promote repo` once per machine in the quiet window. The old store stays on disk until the new state is committed, so processes that already run the old door finish.
- The 12-20 21:3x rule of the parent session: no second format, no old-format reader: the old `implementation/<entry>/<digest>.json` files are only collected, never read.

## Conditions of the parent session (status)
1. Shared files not changeable through a copy: read-only store (0444, hash on every use), copies by clone or real copy, never a hard link (tests: read-only, tamper removed and refused, `nlink` 1, other inode, edit of the copy leaves the store). Windows and Linux: Linux `FICLONE` (btrfs/xfs) else copy, NTFS has no clone so it is a real copy; only macOS was run here, Linux and Windows are unrun and need their own run of `🟦️.test.ts`.
2. One state: defined in the schema (`oneState`): one read generation, a final stat pass, held-back files named in `held` with live and proven sha; tested (held keeps the proven content through collection). The capture rounds that retake the next state already exist; not changed.
3. Use the last complete state at once while a newer one is prepared: predicate `ownSourcesUnaffectedV1` (every manifest digest of the needed entries equal) and the line `using` (state, age, next) are built and tested; the trampoline wiring is Stage 1 and not built.
4. Latest version only, never one in use: `collectStatesV1` (current plus leased) tested, including leased states and contents.
5. Fixed 2048 MB: replaced by a measured value in the design (see the report); not wired.
