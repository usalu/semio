# Handover: dashboard in the status bar and the g1-m03 work (2026-12-24, 08:25 CET)

All my background commands are stopped, no agents run, no live source file was edited by me.

## 1. Menu stage: done, waiting to land
- Stage `~/.local/share/semio/statusbar-dashboard-stage` (13 files, `👷️worker-status/`). **Not on live** at 08:20. Queued and released at "Fleet: raise the shared cache hit rate" for one of its next TypeScript bundles.
- Quick check 0 errors (~07:00), 54 tests pass. macOS menu compiles and self-tests; Windows code only compiled against stubs; no click test.
- Design: `statusbar-dashboard-design-2026-12-23.md`. The menu says plainly that the installed `repo` has no dashboard yet.
- User, after landing: run `repo "./🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/📜️script.ts" client` on one Mac, watch for a permission window, use both menu entries. (Run on 23 Dec before landing: printed usage only, changed nothing.) `worker-status` stays held, nothing reinstalled. Open: remote access asked for a hub reinstall.

## 2. `repo dashboard web|tui`: shortest set, never compiled
- Stage `~/.local/share/semio/g1m03-web-tui-stage` (171 files), not for landing.
- Changed live files: `Cargo.toml` (13 members), `🎛️dashboard/🦀️.rs` (verbs web/tui/cli only), `🎛️dashboard/📦️packages/🦀️rust/Cargo.toml` (4 dependencies).
- New crates, under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`: `⌨️cli/📇️commands`, `⌨️cli/🚥️outcome`, `🎛️dashboard/🎛️console/{⌨️terminal,🌐️web,📡️fleet,🖥️host,🗂️projects,🛂️gateway,🧠️kernel,🪟️view}`, `📇️tree-index`, `📚️library/🏗️build/🧹️cache-gc/🚪️removal-door`, `🤝️shared-worktree/🚶️walk`; plus `🎛️dashboard/🎛️console/🦀️.rs`.
- Compile state: **not compiled**. Two remote runs (3.5 GB, 2 GB; ~32 min each) found no worker with free memory. The hub waiter was stopped before it took a slot.
- Unknown until compiled: which of the 102 console-closure crates that differ from live are needed (143 are equal).
- Missing to be landable: `Cargo.lock`, usage text and README verb table, tests.

## 3. Work from g1-m03: resting
- Table: `wave-g1-m03-layers-2026-12-23.md` (6 layers by dependency: 174/205/195/248/236/95 files; dashboard last).
- Sources: `~/.local/share/semio/unpublished-edits-2026-12-23/g1-m03-dashboard-20261223T1859Z/` (never change) and `…/unpublished-edits-2026-12-23-full/g1-m03/` + `g1-m03.jsonl` ("in-store" rows: `/Users/Shared/semio-store/v1/blobs/`).
- Layer 1 merge: `~/.local/share/semio/g1m03-layer1-merge/` (`decisions.json`); not buildable as is, and made before the full save was complete.
- Decisions: merge by hand, nothing dropped from live; no shims; by coupled sets; files changed after 23 Dec 14:00 CET stay out until the author answers; host-capacity set waits, live's design stays; only one crate stands fully alone (`removal-door`); landing of any layer only after the coordinator's yes, with the file list.
- Borders: history-paths and replica engine not mine; "publish groups" has right of way in `🚉️land/` and `🛰️sidecar/` (send hunk list first).

## Questions to the author(s)
- m03 and g1-m22: boot-time drift is solved twice (live `startSeen`, m03 `identityProven`/`provenAcrossBootsV1`). Which one stays?
- g1-m22: why did the receipt drop the `bootAtMs` check in `holder_drift`? (From reading, no gap: an old grant does not survive a reboot on live; boot-anchor tests 9/9; no reboot tried.)
- m03: is the work changed after 14:00 finished, and can the missing files be provided (two fixtures over the mesh limit, four absent; see the table)?

## Next step
1. Confirm the menu stage landed; then the user's `client` run.
2. Compile the web/tui stage on a free slot: `bun <ticket>/offload-saturation-stage-cargo-remote.ts <stage> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust`, or on the hub `repo stage cargo <stage> -- build -p semio-framework-repo-dashboard` (`statusbar-hub-slot.sh` waits for a calm hub). Check the stage bases against live first.
3. Pull differing crates as the errors ask (`statusbar-g1m03-{need,assemble,root,lib}.py` rebuild the stage; their inputs are the copy folders above).
