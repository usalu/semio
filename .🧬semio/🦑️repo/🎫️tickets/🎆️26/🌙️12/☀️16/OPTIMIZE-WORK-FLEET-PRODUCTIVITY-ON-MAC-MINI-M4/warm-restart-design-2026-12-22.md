# 🔥 Warm restarts in the gate verbs: design (2026-12-22)

## What exists (read from live code)
- **Shell `boot.sh`:**
  - restarts the boot entry in place (warm, same shell) only when the stage exits **75**;
  - any other exit after ≥20 s ends the shell, and launchd relaunches a new `/bin/sh` (cold, needs the Documents grant again).
- **Stage `🥾️entry/🟨️.mjs`:**
  - daemon exit 0/74/75 → the stage returns that code to the shell;
  - other exits → crash backoff and a restart inside the stage (warm);
  - a native takeover (`takeoverV1` → `switching` → `{kind:"reload"}`) restarts the daemon inside the running stage (warmest);
  - a newer `bootVersion` → stage exits 75 (warm).
- **Native daemon:**
  - `supervise` watch (`🛟️supervisor/🦀️.rs` `Watch::tick`) restarts for new code: `Action::Restart` → `Exit::Restart` → process exit **75** → warm.
  - The stall guard exits 75 too.
- **Gate `🕸️mesh/🟨️.mjs` `meshRestartReplicaV1`:**
  - macOS: always `launchctl kickstart -k` (cold).
  - Used by `restart-replica`, `adopt` (when a native is staged or the boot program is newer) and `rebaseline`.

## Consequences for the install A rollout
- The gate that runs on a worker is the worker's **installed** mesh code. Warm verbs shipped in install A cannot make install A's own adopt warm.
- The promotion path is warm on every machine today: the daemon's takeover hands over inside the stage, with no new `/bin/sh`.
- So install A should roll out **by promotion** (with trial hold until the workers are chosen), not by adopt, if the takeover is to stay warm.

## Design (install A, required part)
1. **Restart request** `entry/restart-request.json` `{version, atMs, by, reason}` (schema in 🛟️supervisor):
   - `Watch::tick` gets `requested: Option<u64>`;
   - a request newer than `boot_at` answers `Action::Restart` at once (no stability rule, no self-check: same code);
   - the daemon exits 75, the stage exits 75 and the shell restarts the entry warm;
   - the request file is removed by the new daemon at start.
   - Twins: Rust watch + TS supervisor (`🛟️supervisor/🟦️.ts`), shared fixture cases.
2. **Gate `meshRestartReplicaV1` (macOS, Linux, Windows alike):**
   - when a daemon lives (`daemon.lock` holder) and the stage is fresh: write the request, then confirm a new daemon pid within `Policy.restart.warmConfirmMilliseconds`;
   - only without a living daemon, a fresh stage or a confirmation fall back to today's cold path;
   - the answer names `mode: "warm"|"cold"`.
3. **`adopt`:** when a native or new code is staged, the same warm request (the stage starts the staged native on its next daemon start).
4. **`rebaseline`:** the same.
5. **Trial state:**
   - `native.json` gains `trial: true` (schema `Record`);
   - `nativePromotionDueV1` and `promotion_due` answer false for a trial record;
   - a trial record is never staged by `nativeUpgradeV1` (only adopted explicitly);
   - `release` writes it when published with `--trial`.

## Feature 3 (prepared, after 1 and 2): own-certificate re-sign of staged natives
- **Finding (codesign, 2026-12-22):**
  - store records be2ef157 and fb1d489b and the hub launcher are signed by "semio code signing semio-g1-server.fritz.box" (leaf 083e7071…);
  - the hub's replica native b39454b6 is signed by "Uelis-Mac-mini-2.local" (leaf a557a47c…), all identifier tech.semio.repo;
  - staging (🥾️entry `upgradeNativeFromStoreV1`, 🕸️mesh adopt) never re-signs.
- **Design:**
  - verify the store sha, sign a copy with the machine's identity (non-interactive path of item 1, bounded time, no prompt), install it;
  - `native/receipt.json` {storeSha256, sourceDigest, signedSha256, leaf};
  - the upgrade rule, `installedReplacedV1`, `gate.sha256`, the promotion and the withdraw match compare through the receipt's storeSha256.
- **Coordinator decision:**
  - a refused or timed-out signing never switches;
  - the machine keeps its binary, reports the typed state `signing-refused` and retries later;
  - there is no fallback to the foreign-signed binary.
- **Priority:** second line of defence if the SemioFleetHost switch alone cures the hang (the hub runs a foreign-signed native under the host without a hang).
