# Live overwritten at 00:36 on 28 December: restore by three-way merge

## Where the other version came from
The files arrived from outside this machine's writers: their modification times are older than their arrival (ctime) by seconds to minutes, which a local edit never shows, and the hub (`g1-server`) holds byte-identical copies of the five files compared (read route). The hub's modification times are 22:53 to 23:05 on 27 December; they reached this machine at 00:21 to 00:36. Which machine or agent wrote them on the hub is not known.

Their versions are built on an older state of ours for at least three files (`document-load-effects` on live before candidate 2, `static-site` on the last commit, `typed-operation-unit` on live before l2n). **This will happen again** as long as that writer works on the old base.

## Merged (candidate `restore0036-2026-12-28`, previewed, back-out tested, landed 00:59; reverse patch in the ticket)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`: base = live before candidate 2; 6 overlaps. The other version solves the same two things a second way (its own "importing" notice with cancel, and its own wait for the landing before comparing bytes); ours already has both (operation task band; `importOutcomeV1` + `importLandingV1`) plus the refusal reason and the size offer. Both together declare the same names twice, so ours was taken. Nothing else of theirs was not already in the release copy.
- `OS/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts`: base = last commit; 5 overlaps, decided for the release copy, which already holds their canonical-gzip scan; their one extra line (skip re-scanning a part already verified) is kept.
- `OS/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`: base = live before l2n; merged cleanly: our rebasable-publication block is back, their publication-admission trace stays.

## Left as live has them (their version already holds ours, or is newer work)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/🟦️.ts` (modified 00:17:03, arrived 00:21:27)
- `🌎️hub/Cargo.lock` (modified 00:21:28, arrived 00:30:58)
- `FW/🖱️ui/🧬️contract/🧩️component/🧾️fields/🦀️.rs` (modified 00:30:43, arrived 00:30:43)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/candidate-dependencies.ts` (modified 00:36:14, arrived 00:36:16)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts` (modified 00:36:14, arrived 00:36:16)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts` (modified 00:36:14, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.cases.json` (modified 00:36:14, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧪️tests/🧫️fixtures/🪟️present/🔣️.json` (modified 00:36:14, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🎯️end-to-end.test.ts` (modified 00:36:14, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📱️mobile-mode-menu/🧪️tests/🔬️.test.tsx` (modified 00:36:15, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🧪️tests/🟦️.test.tsx` (modified 00:36:15, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.ts` (modified 00:36:15, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/document-load-wiring.test.ts` (modified 00:36:15, arrived 00:36:17)
- `FW/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🔬️unit/🟦️.ts` (modified 00:36:15, arrived 00:36:17)
- `FW/🖱️ui/🎬️scene/🌳️selection-outline/🧬️.json` (modified 00:36:16, arrived 00:36:17)
- `FW/🖱️ui/🧬️contract/package.json` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🧪️tests/🟦️.test.ts` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/job-activation.test.ts` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🪟️open-window/🟦️.test.ts` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧱️tile/🟦️.tsx` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🟦️.tsx` (modified 00:36:16, arrived 00:36:29)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx` (modified 00:36:16, arrived 00:36:17)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx` (modified 00:36:16, arrived 00:36:29)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎛️marquee-and-gumball/🟦️.ts` (modified 00:36:16, arrived 00:36:29)
- `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx` (modified 00:36:16, arrived 00:36:29)
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs` (modified 00:37:04, arrived 00:37:04)
- raster `Cargo.lock`: the two sides differ in third-party entries; live kept, cargo settles it.

`import-rebase/🦀️.rs`: the release copy reads `IMPORT_W`/`IMPORT_H` there and live does not; a test-only knob, left as live has it.

## Useful work in live that `~/.l/raster/check` lacks (not added to check)
- Terrain: feature picks and selection in `WorldTerrainLayer` and `World3dHost` (new files `🗺️overlays/🎯️picks`, `🕹️selection`).
- Window addressing: a closed named window now expires instead of falling back to the focused one (present fixture).
- `DocumentLibrary` recovery: cancellable, keeps nothing for a retired program, `storeRecoveredV1`.
- Plugin lifecycle: group entries keep omitted tags/dependencies only for the same module URL; `acquiredPluginSourcesV1` refuses an overtaken generation.
- Agent shell: lists only mounted windows, accepts editor targets.
- UI contract: table cell ids and fields, row-action sweep corpus, selection outline.
- Publication admission trace in the typed operation unit (now merged in live).
- Repo/process laws: forced close, release units, unavailable host sample, compiler configuration steps.

## Checks after the write
Linker and import audit of the raster entry on live: 2404 and 2429 modules, 0 problems, 0 missing. Nothing compiled.

## Second look, 01:16: overwritten again

A second delivery arrived about 01:11 (16 files with modification times 01:04, arrival 7 minutes later), beside 7 files written locally between 01:04 and 01:08 (modification time equals arrival). The three files merged at 00:59 kept their content, except that `typed-operation-unit` got one intended local line (tool and utility choices outlive a document edit).

Merged and landed 01:18 (`restore0118-2026-12-28`, both clean three-way merges, back-out tested, linker and audit 0 problems):
- `📤️document-transfer-tabs/🔶️scope/🟦️.tsx`: the static-site "replace unsaved work" gate was gone; base = live before l2n.
- `📚️DocumentLibrary/🪝️shell/🟦️.tsx`: recovery lines of the release copy were gone; base = the bundle tree.

Left as live has them, not from any raster landing: four repo build tests and launchers under `📚️library/🏗️build/…` and `♿️action-argument-gate/🟦️.ts` (conflicts with the release copy, decided for live).

## Follow-up 01:19

Reported on the repo's blocker channel as a confirmation of `g1-m17-310` (replication overwrites newer files with stale content). `ledger.py` (with `landed-ledger.json`, 927 files) reports in under a second which landed files no longer hold their change; `land.py` runs it before every preview or write against live and records each landing. At 01:19: none lost.

## Correction and third pass, 01:19 to 01:30

The unread messages in `.cache/f/agents/inbox` (from the change-sets session on `g1-server`) correct the picture: several machines, this one included, sent changes built on older versions; the hub merges or picks a winner and keeps the losers. `g1-m17-310` got that correction. `merged-for-authors.md` checked against the restores: nothing the hub lists was removed. Current hub versions adopted on top (`hubfix-2026-12-28`): the recovery `try/finally` in `DocumentLibrary/🪝️shell`; the `above !== undefined` hunk taken with it in `document-load-effects` was taken out again (`dle0127-2026-12-28`, ae26c5eb8112e9deb: it undid a guard, and the judged import must not be awaited).

Losses older than 00:20 (lines a landing added, still in check, gone from live), merged back (`old0128-2026-12-28`): media-bridge `Cargo.toml`, `document-transfer-ref`, instance jobs `components` (the declarations split), and the `import-busy` text only in `transfer-checkin-tutorial` (live's Mod+S/Mod+O functions stay). `store/operation-wire/edit` was merged and put back: live's newer payload bound wins. Not merged, newer work in live: `build-owners.json` (38 lines; not looked into), keyboard-areas, Paint2dHost editing, agent-shell-state port, backbone document-event messages, contributions-refresh, focus-and-input, ui scene documents.

New files: 111 of 1413 created here since 27 December 05:00 are absent on the hub (`hub-missing-new-files.md`), 10 of them used by files the tree holds; reported as a confirmation of `g1-m20-427`.

From now only this agent writes raster and renderer files to live. `land.py`: merges against live as it is at the write; writes new files alone first when a set also changes files; then refuses the importers until the hub holds the new files (`--no-hub` overrides).
