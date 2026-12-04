# Preview restoration and Energy release — December 4, 2026 (evening)

## Preview on port 6033: restored and verified

- Cause of the outage. The verified preview (PID 56124) did not die from a dead scheduler holder. The scheduler journal records a `cancelled` event for its capacity ticket at 20:20:05 CET, and the process was gone afterwards. The host was in a danger-level memory state (swap 10-17 GiB, load 12-15), and the Warden cancels granted processes at that level. The "Queued in the scheduler writer queue" lines in its server log are heartbeat convoy output, not a stuck holder: the holder pid changes continuously (97555, 90924, 7361, 22715 ...), each of them a short-lived heartbeat or compile ticket that completed normally (22715 is a finished `cargo` ticket: journal `completed ... repository:command failed (101)`).
- Stale-holder check. At 20:57 the scheduler directory (`~/Library/Caches/semio/scheduler`) had no `holder.json`, an empty `queue/`, and an unheld `lock`. The existing recovery (kernel lock plus start-token liveness, `decide`/`wait_turn` in `🔒️writer/🚦️queue/🦀️.rs` and `🚦️queue/🟦️.ts`) already reclaims a dead holder's record (`lockReclaimed`), so there was no defect to fix in the scheduler code. No scheduler code was changed.
- Supported entry point. I did not use `repo run @semio-tech/semio-tech-play:serve-standards`: it selects the prototype cohort for the live tree and cannot serve the verified managed-checkout cohort (see `norm-dev-preview-2026-12-03.md`).
- Restore. New ticket script `restore-norm-preview.py` reuses the verified launcher (`promote-verified-norm-preview.py`) with `interactive_service=true`. It runs under `repo tools exec --light python` (the system Python 3.9 has no `hashlib.file_digest`). It re-authenticates the published browser store against the 45 recorded hashes, starts `serve-play-native.ts` from managed checkout `.cache/s/7474e93ae456` under a retained 768 MiB interactive-service reservation, warms the first request, and then runs the same delivery verification (`verify-play-components.mjs delivery`) as the original promotion.
  - Attempt 1 failed on a concurrent edit by another agent: `checkout-snapshot` read `schema.definitions.ReusePolicy` before its schema file had it. It cleared by itself.
  - Attempt 2 launched but the delivery check timed out in Vite's first dependency optimization under load and the script terminated the launch group. Attempt 3 added a long warm-up request and three verification retries; it passed.
- Result. `Restored verified preview PID 4954 on http://127.0.0.1:6033`. HTTP 200 and the 3,905-byte shell on 127.0.0.1:6033. The delivery verification compared all five components, nine artifacts each (45 hashes), against the recorded verified cohort and passed. `repo capacity status` shows the `interactive-service` grant (768 MiB). `🗑️generated/norm-live-preview.json` records PID 4954, cohort `full`, source `7474e93ae456`.
- Not verified here. Browser interactivity beyond the delivery hashes (the previous 15-route/15-pane/Apply-Undo replay was on this same cohort and is unchanged). Warden danger-level cancellation of an interactive service can recur on this host; nothing in this work changed that policy.

## Energy release: link-memory fix applied, build not yet completed

- Root cause of the failed link. Energy was the only Norm component still selecting the release row `release-wasm` (opt-level s, 16 codegen units, thin LTO), because `semio-hub-norm-energy-component` was missing from `PolicyProtocol.leanCompositions.release`. The other four Norm components already use `component-lean` (same opt-level and codegen units, `lto = off`). Thin LTO over the whole ~800-unit Energy closure is what needed 6,144 MiB plus a 2,458 MiB margin at the final link. The prototype row already links all five Norm components lean, and `semio-hub-energy-component` already links lean in release with a regression test.
- Fix (long-term, schema-first). Added `semio-hub-norm-energy-component` to `leanCompositions.release` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`. Updated the neutral corpus `🧪️tests/🔣️.json` (`normReleaseLinks`): Energy alone and Norm plus Energy now expect `lto: off`; a mixed Energy plus an unlisted composition (`semio-hub-bim-component`) expects `thin`. The corpus is read by the existing test "large Norm release links select the existing component profile without LTO", which checks the SQL set-difference oracle and the rendered Cargo TOML. The profile test file passes: 19 pass, 0 fail, 1,015 expectations (`bun test` through `repo tools exec --light bun`).
- Evidence the fix applies. The release run now names the pass `release-00-lean`. The earlier failed run named it `release-00`.
- Size caveat. A lean link has no cross-crate LTO, so the Energy core may be larger than the prior thin-LTO release (132,388,037 raw bytes). The release recipe strips metadata above 128 MiB of core anyway (see `energy-release-optimization-evidence-2026-12-04.md`). Measure the actual size when the build completes.
- Build attempts (all with `SEMIO_OFFLOAD=never`, `SEMIO_UNIT_CACHE_REMOTE=off`, `SEMIO_COMPILER_PARALLELISM=1`, the acceptance script's `release-energy` command, snapshot root `7474e93ae456`):
  1. Waited 13.5 minutes for the 4,096 MiB command grant (other agents held the capacity). Then failed in Cargo workspace synchronization: `Duplicate Cargo workspace members[211]` for the `📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧿️companion` crate, caused by another agent's in-progress module move.
  2. Admission after about 21 minutes, the workspace error had cleared, the lane check passed (20 GiB free for the 19 GiB expectation), the build reached the `release-00-lean` Cargo pass. The Warden then cancelled the describe process (`pid 19417`, 22:00) at host danger (2.3 GiB available, swap 16 GiB): `Cargo exit 143, 0 units finished`. Report: `.cache/b/r/m/components/runs/wEfCM8V/r/report.md`.
  3. Resubmitted (`🗑️generated/preview-energy-release-lean-link-3.log`).
- Not done: the Energy release artifact, the five-component release acceptance (`run-norm-cohort-acceptance.py`), the 15-route release browser replay. They are blocked on this host being quiet. Fleet offload of finals was not used (the previous signed slot count was zero).

## How to finish (exact commands)

After the Energy `release-energy` run exits 0, run the acceptance from the repository root with the retained evidence of the same source `7474e93ae456`:

```
NORM_ACCEPTANCE_PRESTARTED_LEAN=codex-dec4-norm-authority-cohort-release-lean \
NORM_ACCEPTANCE_PREBUILT_PROTOTYPE=codex-dec4-norm-authority-prototype-preview \
repo tools exec --light python -- <ticket>/run-norm-cohort-acceptance.py <ticket> codex-dec4-structural-authority-joint <new-run-name>
```

The three run names were checked against their logs: the lean batch ends `release-lean exit=0` on digest `7474e93ae456...`, the prototype model pass ends `Norm prototype models exit=0` on the same checkout, and the scoped Structural replay `codex-dec4-structural-authority-joint` ends exit 0 on the same checkout. The script then runs `release-energy` (cache hits), the 15-route full-play browser replay for the release profile, and the profile-independence check.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json` (Energy added to the lean release list)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🔣️.json` (Norm release link corpus)
- Ticket: `restore-norm-preview.py`, this report, logs under `🗑️generated/` (`restore-norm-preview.log`, `norm-live-restore-*`, `preview-energy-release-lean-link*.log/.pid`, updated `norm-live-preview.json`).
