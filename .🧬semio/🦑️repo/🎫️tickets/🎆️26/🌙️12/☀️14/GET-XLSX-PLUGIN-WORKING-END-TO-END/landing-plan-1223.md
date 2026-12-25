# Landing plan (prepared 2026-12-23, about 19:55; nothing applied)

Stage `S` = `/Users/ueli/.l/3f08/xlsx-work/features-large`, scripts `B` = `/Users/ueli/.l/3f08/xlsx-work/bin`. The base under test is `xlsx-next` since 19:50 (live of 19:28 plus the stage).

## Order

1. A pass on this base is green (component, halves A and B, browser); results in the approval table of `merge-features-1223.md`: touch `xlsx-work/base-built.stamp` when the first build on this base has finished, then `python3 -I B/approvals.py <ticket>` (only later logs count; "built programs" suites before that run old builds).
2. Wait until live has been quiet for 10 minutes and complete: `python3 B/landing-guard.py` (with `S/landing-guard.hold` removed).
3. Merge the rest: `python3 B/landing-merge.py`; conflicts by hand with `python3 B/conflicts.py <dir>`; then `python3 B/landing-check.py` exits 0. Moves so far: `live-moves-after-candidate.md`.
4. Check the merged rest (names: `B/semantic.py <xlsx-next> <tree of then>`, locks: `zsh B/locks.sh <tree>`, TypeScript: `zsh B/ts.sh --check ... typecheck-stage.py`).
5. Rehearse on a clone of the touched live files of that moment: `cp -c` each path of the stage into an empty folder, then `python3 -I B/rollback.py --save <clone> <dir>`, `python3 -I B/landing-apply.py <clone>`, `python3 -I B/rollback.py --restore <clone> <dir>`. Rehearsed at 19:55: 1798 paths applied with 0 differing, 986 files restored and 812 removed, check passed again.
6. Claims, then save, then apply (below).
7. Descriptors (below), release claims, close.

## Claims and apply

- Sets: `python3 -I B/landing-apply.py /Users/ueli/Documents/semio --check --plan <dir>` writes one path list per set; today 9 sets (812 new, 720 changed, 266 deletes; at most 250 paths each). Regenerate them after step 3.
- Before the first write: claim every set (`repo claim add <paths> --agent=<applier> --note="XLSX landing set N"`; MCP `claim_add`, at most 256 paths a call). A refused claim names the holder: stop, write nothing.
- `python3 -I B/rollback.py --save /Users/ueli/Documents/semio /Users/ueli/.l/3f08/xlsx-work/rollback`
- `python3 -I B/landing-apply.py /Users/ueli/Documents/semio --live` (checks every base before writing and again per write, restores on a failure). Never `repo land batch --dry-run`: it applies.
- Emptied folders of deleted files stay; remove them by hand.
- Release after the descriptor step: `repo claim release <paths> --fixed --agent=<applier>`.

## Descriptors

- App channel is 27 in live, on both sides: Rust `CHANNEL_VERSION: u32 = 27` and TypeScript `APP_CHANNEL_VERSION`, `BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION`, `DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1` = 27 (the other constants at 15 and 18 belong to other channels). The stage changes none of them.
- Committed descriptors: 73 at 25, 2 at 26 (`stdio-media`, `note`). 10 of the 25s are stdio's.
- After the apply and a green native component build: `repo run workspace:components -- describe stdio stdio-office` (ids as `components describe --help` lists them; not run yet, ids unverified; `--profile release` for the release pair). The other stdio extensions need the same verb with their ids. `describe --all` would write other owners' descriptors: not ours; blockers g1-m16-636 and -638 tell them.

## Rollback

- Immediately after a bad apply or a red check: `python3 -I B/rollback.py --restore /Users/ueli/Documents/semio /Users/ueli/.l/3f08/xlsx-work/rollback --live`. It brings back every overwritten and deleted file and removes the new ones, but only where live still holds what the landing wrote; paths somebody changed since are listed and left, to be merged by hand (base = `S/base`, ours = `S/tree`).
- Descriptors written in step 7 are not in the save: note them before (`describe` writes only the named owners) and restore them from the archivist's last commit by copying the file content, not with a git command that writes.
- Keep `xlsx-work/rollback` until the archivist has committed the landing.

## Open before the landing

- `xlsx-work/stages/hub-durability-fixture` (aafa010367e528522: one test file, base = live; the folder-hub durability fixture lacks `localOnly`, 7 of 7 fail on live, 7 pass with it, as its author reports) lands on its own, independent of this stage and of `cas`.
- `xlsx-work/stages/cas` is its own stage and no part of this landing. Live's native folder code does not match its endpoint (`write_archive` returns nothing); `semio-os-store-sync-native` is in the hub lock, so a full hub build fails in live without that stage or another repair.
- The stdio workspace lock needs `json-patch` from the offline registry.
- Never land: the four `📸️jpg` io files that `xlsx-next` holds at their 14:22 state so that the build compiles (live's `📈️progressive` is unfinished, its author is at work). They are not in the stage; take nothing from `xlsx-next`.
- Already rebased on newer live (their base in `stage.json` is the live file of their rebase, so the landing check compares them with live, not with 19:28; `xlsx-next` gets the changes as patch scripts `hidden-tabs.py`, `surface-hidden.py`):
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️window-scope/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🕰️host-clock-shells/🟦️.test.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖥️view-model-surfaces/🟦️.tsx`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx`
  - `🧰️framework/🔨️modules/🛂️manifest/📋️app-definition-refresh-and-context-menu/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️mounted-window-refresh/🟦️.ts`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️mounted-window-refresh/🧪️tests/🧫️fixtures/🔣️.json`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️mounted-window-fetch/🟦️.ts`


## Live moves since the switch (merged 24 December, about 07:10)

Resolved in `~/.l/3f08/xlsx-work/stages/live-moves-resolved` (33 files, bases = the live versions merged on). `features-large`, `xlsx-next` and live are untouched. Nothing is compiled or type-checked. At landing, after `rebase1224/resolved.py` reports no new conflicts:

    python3 -I ~/.l/3f08/xlsx-work/rebase1224/apply-resolved.py --apply

| Conflict | Decided | Why |
|---|---|---|
| pptx-to-presentation test | live's file, only `XmlChildren` for the empty element | our other lines were the old live state; `sample_pptx` is `pub(crate)` with no user outside the file |
| `Engagement` | live's wrapping row and `compactControlText`; of ours only the size class of written options; the scrolling wrapper is gone | wrapping replaces scrolling; `ButtonGroupItem` does not size itself to wide text |
| `Window` | both: our two constants and live's `WindowToolPrompt`; live's `quickOptions` items | `ActionGroupItem` sizes wide text itself now, so our class is not needed there |
| plugin crate re-exports | live's line plus `WindowEngagementSelectItem` | union |
| cad `Cargo.toml` | live's dependencies plus our `semio-plugin-document-media` and `[[test]] paged_reopen` | both needed |
| `hub/Cargo.lock` | live's file | regenerate offline at landing |
| folder endpoint `write_archive` | ours (with `held`, returns `Option`) | superset of live's returned bytes; all callers in the stage use it |
| `Icons` | live's `isWideTextIcon`; our `leading-none min-w-fit` dropped | live covers wide text; our law now expects `w-auto` and `overflow-visible` |
| transient notice | live's position and box classes; our described close button | live does not describe the button |
| `contour-label.ts` | live's file | decided: live wins |

Gone in live: `🔀️actions/🧩️session-and-topology` moved into `dispatch-app-switch` (our `host_clock` is there); live's `boot` builds two more `ViewModel`s, which got `host_clock: None`. cad `spatial-media.rs` moved to `🧪️tests/🛰️mounted-runtime`, which got our two `file_*: None` fields. Both old paths leave the stage.

Clean merges read for meaning (`🧵️instance` files, ShellHost, I18n en and de): no line of either side is missing or doubled; `keep_load_effect` callers pass live's new verb.

Open:
- Regenerate `🛂️manifest/🤖️generated/🪪️manifest` from the merged sources; do not land the merged text (`rebase-1224.md`, last section, also lists the icon files).
- Never land: the four jpg io files, `TiledMapHost`, trace prints. None of them is in these merges, and no trace print is left in `features-large`.
- Live's notice tones now put `text-destructive-foreground` on `bg-popover`; contrast not checked (live's own change).
- Type check, TypeScript suites and Rust build of the merged files are still to run.
