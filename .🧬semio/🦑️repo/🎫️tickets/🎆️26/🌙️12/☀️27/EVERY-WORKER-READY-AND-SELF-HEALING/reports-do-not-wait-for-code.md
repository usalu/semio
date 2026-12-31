# ⏳️ Reports do not wait for code (held, 30 December 2026)

**State at 23:50.** Rust stage: **written, not compiled, its tests never run.** TypeScript stage: written; new test seen red on live text; **green run and type check not run.**

Nothing landed, published, approved, sealed, installed or started. Live tree untouched except this file and two run scripts beside it.

## Cause (live text)
Under `🤝️shared-worktree/`:
- `🩺️attest/🩺️attester/🦀️.rs:211` asks `admit` before `:263` writes the report, on the one thread that attests (`🔁️replica/🏃️daemon/🛡️fleet/🦀️.rs:123`, `:167`).
- `🛡️fleet/🦀️.rs:79` → `offered` (`:56`) → `list_store` → `list_in` (`🔁️replica/🛟️supervisor/🔏️code/🦀️.rs:24`): every name of `v1/bootstrap/code`, one `sealed.json` read per digest name, for a question about one digest.
- `🔏️code/🦀️.rs:164` `remove_dir_all` takes the seal first; `:167` only looks at `.tmp-` and `._` names, so a broken-off deletion stays for ever.
- Found beside it (read in the text, shown by a test case): `._` entries are files, and `remove_dir_all` cannot remove a file, so they were never removed.
- Measured before (17:55, `reports-and-rounds-2026-12-30.md`): 2,798 names, reports up to 787 s late; after the dead copies were moved aside at most 69 s.

## Stage `~/.local/share/semio/reports-do-not-wait-for-code-stage` (Rust)
- (a) `code::store_offers(store, digest, file)`: one seal read, no listing. `offered` asks only for the digest in question.
- (b) `prune_store`: a copy is renamed to `.tmp-prune-…`, dated now, then deleted. A later prune removes, after one hour unchanged: `.tmp-…` folders, `._` files, and digest folders whose `sealed.json` is **not found** (another read error keeps them). Writers never fill a digest name: `publish` and `publish_bootstrap` build under `.tmp-…` with the seal last and rename (TypeScript twin too).
- (c) `Attester::tick` writes the report, then asks and checks. `pending` therefore appears one report later (at most about one heartbeat). The self-check of new code still runs on this thread: it can delay the following report, no longer the one that is due.
- (d) `prune_keeping` leaves out copies with a live use mark: `code_use_holds` plays the vectors of `codeUseHoldsV1` (`🪧️code-use.json`); the daemon reads the process. No manifest changed.
- Not changed: `share_code` and `store_holds` (seal check at start, every 60 s while unsealed, own thread) still walk the whole listing; the local pruner does not rename.

## Stage `~/.local/share/semio/reports-do-not-wait-for-code-ts-stage` (TypeScript)
- The same walk for one digest was `admitCodeV1` (`🔁️replica/🧮️operations/🟦️.ts:538`): now `storeCodeHoldsV1`, one read.
- `pruneStoreCodeV1`: the same rename first and leftovers.
- `listStoreCodeV1` stays a listing where the newest copy is searched (newer code, sharing).
- Overlaps the held `code-cleanup-renames-first-stage` (same function; that one also reports failures, but edits a schema `.json`). Whoever lands second has to merge.
- Seen, not changed: `🥾️entry/🟨️.mjs` (offers at boot, about line 594) and `🚑️healer/🟨️.mjs` (about line 224) walk the folder too.

## Which digest moves (read in the source)
- The "new code waiting" of the native sync is the **native** digest (`NativeProbe`, `🩺️attest/🧬️code/🦀️.rs`): every `.rs`, `Cargo.toml`, `.json` under `🧰️framework` without tests and fixtures.
- TypeScript stage: only `.ts` outside tests, plus tests and fixtures. It does **not** move the native digest. It does move the TypeScript code digest of the module, so a new sealed copy of the scripts is shared later.
- Rust stage: **moves it.** Every sync then shows new code waiting until a binary for that digest is published.

## What landing would restart
- Rust: nothing by landing alone (inferred); with the release, every sync (and the `repo` binary all roles use). Until then the running old code asks its question again and again, with the walk, so land it only with the dead names moved away.
- TypeScript: no sync restart (inferred from the digest above). Whether a script role restarts on a new copy was not checked.

## Evidence
| What | Command | Result |
|---|---|---|
| Python oracle, offer and prune (Rust cases) | `python3 -I …/🧹️store-walk.py` in the Rust stage tree | 10 cases, 0 failed, exit 0 |
| Python oracle, order of report and question | `python3 -I …/🐍️report-before-question.py` | 2 cases, 0 failed, exit 0 (a small model of the order, not of the code) |
| Python oracle (TypeScript cases) | `python3 -I …/🧹️store-leftovers.py` | 9 cases, 0 failed, exit 0 |
| TypeScript, new test on live code | `parallel-stage-test.sh reports-do-not-wait-for-code-ts-RED-CHECK-ONLY-stage …/🧹️store-leftovers.test.ts` (twice, about 20:18 and 23:10) | 0 pass, 1 fail: `Export named 'storeCodeHoldsV1' not found`; `OFFICIAL no`, as expected. The whole file stops at the import, so the prune behaviour is not shown red by itself |

Cargo runs, all of `reports-do-not-wait-cargo.sh`; **none reached a crate of this change**:

| When | Step | Result |
|---|---|---|
| 20:43 | red | both cargo calls exit 101 **before compiling**: the scratch copy lacked workspace members outside `🧰️framework`. No proof of anything. The script has since been mended (members struck, unpacked crates served offline); `cargo tree --offline` then resolved, exit 0 |
| 20:49–21:07 | green | compiled dependency crates only (about 15), ended by the coordinator for a landing (exit -15) |
| later | green, red | ended in the queue by the coordinator |
| about 23:36 | green | refused by the script: 33 GiB free, limit 35 (exit 75) |
| after it | red | ended by the coordinator (exit 143) |

Stage sums (`stage-sum.py`), bases equal to live at 23:47:
- `3ed9837b0b7b495ea6b6c90d28f8b138e22a59614654d0bf043faee0869b02b6` 12 files, `reports-do-not-wait-for-code-stage`
- `ce7a1face8bf09ebba7dbc9a5511117d43bfb56df566ef9ce3c0ec6752dbe74c` 5 files, `reports-do-not-wait-for-code-ts-stage`
- `eb10bd8bbe854cea144deb6f301055e1cafbbc9666c803d756991b1436f1cec9` 3 files, `reports-do-not-wait-for-code-ts-RED-CHECK-ONLY-stage`
## Not run
- Rust: no compile, no test (neither red nor green), no clippy.
- TypeScript: the green run (`🧹️store-leftovers.test.ts`, `🪧️code-use.test.ts`, `🟦️.ts`) waited for a turn on the light lane and was ended at 23:47 to finish; type check not run (goes into the fast landings' joint check, as the coordinator said).
- No measurement on the real store after the change.

## Copies made (for the sync-kill question)
- About 18:30–18:38 the run script's `setup` cloned the whole `🧰️framework` (`cp -cR`, 7.5 minutes) into `~/.local/share/semio/scratch-late-reports-target/tree`, directly, not in a slot. This was before the rule against whole-folder copies reached me.
- Hand copies (`cp`, `mkdir -p`) went only into that private clone and into stage trees, not into a test mirror with links into live; the written paths of the clone were checked to resolve inside it.
- The scratch folder is deleted.
