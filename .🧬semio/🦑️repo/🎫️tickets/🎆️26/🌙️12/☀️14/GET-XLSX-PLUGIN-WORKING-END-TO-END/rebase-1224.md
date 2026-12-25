# Rebase onto live, 24 December (prepared, not switched)

State 03:50. `xlsx-next` and `features-large` are untouched. Work folders under `~/.l/3f08`: `xlsx-work/features-large-1224` (merged stage, 1912 bases, 266 deletes), `xlsx-work/tc-live1224` (live snapshot), `xlsx-candidate` (new build folder).

## Switch

    zsh /Users/ueli/.l/3f08/xlsx-work/rebase1224/switch.sh

Only while nothing builds from `xlsx-next`. It carries what arrived in `features-large` since (stops if a file needs a hand), lays the stage over the candidate, swaps the folders (old ones stay as `xlsx-next-1422` and `features-large-1922`) and puts the traces back.

## Moved files

47 staged files had moved in live: 37 merged cleanly, 10 by hand (`rebase1224/resolve.py`).

| File | How |
|---|---|
| pptx-to-presentation import test | live's imports and fixture, our `XmlChildren` |
| framework `lib.rs` re-exports | union; `IoEntryDirection` dropped because live dropped it |
| ui CSS | both blocks |
| `natural-file-action` | live's several-file batch and seeds, our picture reduction and per-file seed on top |
| wgpu shell keys | live's physical-digit match replaces our symbol table; our `plus` case stays |
| palette chord test | ours (`alt+q`) |
| input views | live's typed text limit, autofill and file field, our grid-cell behaviour on top |
| media clipboard, file drop port | live's `readAs`, our wider `args` |
| transfer notices | live's `byteExtentTextV1` replaces our byte text; our over-limit notice uses it |

## Not live's state

- `TiledMapHost`: live's place finder imports `🔎️place-search`, which does not exist. The candidate holds the folder from `xlsx-next`. Never land it; take live's once it is complete.

## To look at

- Six new module targets are missing in live itself (test files of pixels pages, gif encode job, external link, edit identity, ifc catalog law; `⚡️idf` `📸️snapshot`). Lib tests of those crates will not compile.
- Live's sweep of new crates was still running: the snapshot of framework, hub and stdio was taken after 10 quiet minutes at 02:58; `🧩️puzzle` and `🔱️trinity` were brought over at 03:16 without that wait because the hub workspace needs them. Live files moved later are not in it.
- Type check: 262 files, 7 new errors. Six come from eight files that `features-large` held without registering them (`document-status`, `natural-save-settle`, `detached-copy`, `paged-parent.rs`, moved-formulas fixtures); they are registered in the copy now. The seventh (`workflows` missing, `artifact-opening/catalog`) is unexplained. The repeat did not get memory; it waits as queue job `2130-typecheck-1224.sh` (result `logs/typecheck-1224.txt`).
- `features-large` holds debug output in `paged-one-item/mutation-apply` (`TWO-ITEMS`, `BEGIN-CLOSE-SKIPPED`): remove before landing.
- Live added `notices` to a media export (no producer or host reader yet); ours carries `omitted_results` to the host. Both are kept; ours should move onto `notices`.
- Live added `Effect::IoRun`; its payload crosses as numbers, not as octets.
- Names live uses and defines nowhere, judged by reading: none in plugin, store or reactor crates; some in the wgpu terrain and map renderer and in hub composition tests.
- The four jpg io files no longer need holding back, by reading only.
- Import walk: the candidate reports what live reports. Lock files: both workspaces read offline.

## Generated files outside version control (24 Dec, 06:45)

The snapshot of 02:58 held outdated generated files; the shared version regenerated them at 03:51/03:52. Taken over: styling tokens, palette theme, ui-contract. Still to do:

- Before the next wasm build: take over the 8 files under `🖼️assets/🔣️icons/🤖️generated` together. `merged-6-slim.wasm` contains the old `ICON_PACK_SHA256`, so the pack must not change without a new wasm build.
- At landing: regenerate `🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts` from the merged sources; ours lacks the shared version's new types (staging, component scene).
