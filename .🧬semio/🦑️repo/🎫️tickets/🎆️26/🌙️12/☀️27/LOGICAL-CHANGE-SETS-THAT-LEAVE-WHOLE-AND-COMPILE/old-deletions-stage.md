# 🕳️ `next-binary-old-deletions-stage` (31 December; NEVER LAND; not compiled, not run)
7 files on `next-binary-speed-and-keys-stage` (unchanged, sum fa31455b…). Sum `058c5a98fafeefa0894bbe9613d88518da98224314cebef1f24efeec55b2e082`.

## Rule
1. At the first start every shared path the register holds as put or link, whose file is not on the disk and whose delete no journal of this machine carries, is noted as `gone` in both copies of `first-start.json`.
2. A noted deletion is not sent and the register and manifest stay as they are; nothing fetches the file that did not before (a newer put of the fleet or a receive-only restart still writes it).
3. It leaves the list when the file is there again, when the delete of the fleet has been applied, or through `.cache/f/old-deletions-confirm.json` (`version` 1, `count` at least the number held, taken once).
4. A path still waiting to be applied is noted but neither counted nor confirmable; an arriving new content writes it, an arriving put of the same content leaves it missing and then it counts.
5. Later deletions leave as before; with a lost list none leaves; a list written without `gone` gets the deletions noted at the next start.

## Crates to check
`semio-framework-replica-engine` (with test target `scenarios`), `semio-framework-replica-engine-refresh`, `semio-framework-replica-journal`, then `semio-framework-replica-daemon` as dependent (name not looked up).

## Below `.git/` (second round)
Held like shared files (HEAD, refs, packed-refs, objects, packs), counted apart: `old-deletions` reads `shared + git`; the confirmation counts both. A held `.pack` holds every file of its pack; a companion that alone was missing is held only while the `.pack` is on the disk, so a later replacement leaves whole. Retired-pack paths (`expand_retired_packs`, `derive_retired_packs`) pass the same hold before the delete brake; pack files of the fleet that are missing at the start are noted even without a register row. Absorbed loose objects carry a delete row and send nothing. The pack tests of the engine open without a first start and are not touched by the hold.

## Who publishes, and `note_first_start` (lines of `next-binary-speed-and-keys-stage`, `🔁️replica/`)
One host opens a replica outside tests: `🏃️daemon/🦀️.rs:247`, which calls `note_first_start` at `:280` before the turns. Its publish calls all come after: `🏃️daemon/🦀️.rs:303` (`walk_turn`), `:528`, `:555`, `:581`, `:687`, the git glue's `publish_stage`, `🔄️engine-refresh/🌿️stage/🦀️.rs:51`, and `publish_reasserted` (`📮️publish/🦀️.rs:1190`) from the follow turn. No production caller publishes without the list; only tests and benches do.

## Limits
A file that returns and is deleted again between two publish passes stays held. A deletion between program start and the taking of the list is held. A confirmed release of 200 or more meets the delete brake. With many held git objects every publish pass looks at each of them (not measured). No TypeScript twin and no schema describe the list.
