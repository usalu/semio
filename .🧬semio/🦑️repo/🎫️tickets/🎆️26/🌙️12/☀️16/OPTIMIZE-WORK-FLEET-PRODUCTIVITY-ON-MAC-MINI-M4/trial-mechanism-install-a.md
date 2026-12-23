# 🧪 How the 10:00 trial of install A on m18 runs (2026-12-23)

It is today's mechanism, as with be2ef157. Nothing new is needed and nothing of install B (`--trial`, trial records) takes part.

## Steps
1. **Capture (hub, ~07:35):** `repo run repo-mcp:install` publishes
   - an ordinary (non-trial) native record `v1/native/darwin-aarch64/<ms>-<sha16>/` (native.json + repo + release members), NOT promoted;
   - the sealed code `v1/bootstrap/code/<sourceDigest>/sealed.json`, which lists `bin/repo-darwin-aarch64` with the binary's sha.
2. **Trial start (10:00):** from the hub, `bun …/🕸️mesh/🟨️.mjs call g1-m18 adopt <sourceDigest>` (gate verb `adopt`, the old gate 39 on m18). m18 writes the code into `entry/code/<digest>`, stages the native (verified sha) and restarts its replica: today a cold `kickstart -k`, as at 08:21 today.
3. **Why no other machine takes it before minute 30:** the upgrade rule (`nativeUpgradeV1`, 🥾️entry/🟨️.mjs:1060) stages only PROMOTED, not withdrawn records. An unpromoted record is ignored by every other daemon. Only a daemon that RUNS the binary can promote it: `promoteVerifiedNativeV1` (:1131) requires the running sha = the record's, healthy, no rebaseline, uptime ≥ `promotionDwellMilliseconds` (1,800,000). The Rust twin `promote_running` is the same. So until minute 30 only m18 can write promoted.json.
4. **Go (minute 25):** leave it running; m18's own daemon writes promoted.json at minute 30. Then every daemon stages it within its 5-min upgrade look plus 10 min of quiet after publication (`takeoverQuietMilliseconds` 600,000; for daemons up < 30 min, `dwell` holds), and hands over warm (`takeoverV1` → `{kind:"reload"}`).
5. **No-go (withdraw, by minute 27):** `bun "<entry>/boot.mjs" withdraw --sha256 <sha> --reason … --store /Users/Shared/semio-store --by g1-server` writes withdrawn.json.
   - Promotion is then impossible: the JS (:1134 `row.withdrawn!==null`) and the Rust (`withdrawn.is_none()`) promoters skip it.
   - m18 keeps running the binary (nothing is removed) and switches back warm to the newest promoted record (fb1d489b) at its next look once its uptime is ≥ 30 min (dwell hold).
   - Other machines: unaffected; they never staged it.

## Proven today (be2ef157)
- adopt m18 08:21:56–08:22:13 and m20 08:35:46–08:36:09: native staged, replica restarted, beat back in ~90 s.
- No other machine staged be2ef157 all day (attest: only m18/m20 on 004feaaf).
- withdraw 15:28 (rc 0, withdrawn.json); read back with boot 57's own `nativeRecordsV1`/`nativeUpgradeV1`: action "stage" fb1d489b.
- m18 and m20 back on e13d499a (fb1d489b) at 15:49 and 15:55 by their own warm takeover; beats < 1 s for the following 70 min.

## Open before the trial (coordinator's conditions)
- `a_staged_binary_that_was_withdrawn…` green, or proven to be the step limit only (same result on the baseline alone, green with a longer limit in the same run).
- At the trial's start, one real check on m18: a withdrawal reaches it, and after how many seconds. The look interval is `upgradeEveryMilliseconds` 300,000, so expect up to 5 min. If it takes longer than 2 min, the no-go decision moves forward by that much.
- Not covered by this trial: the warm restart verbs, trial records and the withdraw-cancels-staged-switch rule (all inert until install B's boot bump).
