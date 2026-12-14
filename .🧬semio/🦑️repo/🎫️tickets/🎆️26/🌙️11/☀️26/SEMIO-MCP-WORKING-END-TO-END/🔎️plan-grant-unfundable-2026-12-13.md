# plan-grant-unfundable with "measured 0 MB" (2026-12-13)

Root cause (slice-pool `🟨️.mjs`, `refused`): a slice that was never measured (peakSeen 0) could not be funded now (the capacity broker offered only 1076 MB of the 3022 MB it needed, with a wait expiry or memoryNeverFits refusal). The pool had no run-alone path for an unmeasured load, so it fell into `refused(...)`. That function discarded the real cause and fabricated "measured need above the <alone-ceiling> MB the host can give even alone". The template then printed peak=0 and cap=14336, which is self-contradictory.

Fix:
- `refused` now rethrows the original failure unless the measured peak really exceeds the run-alone ceiling.
- `unfundable` uses a new message `host-slice-grant-unmeasured` (en/de, in `resident/🧬️schema/🔣️.json`) when peakSeen is 0. It shows the real reason and no fake "measured 0 MB".
- Test: appended to `resident/🧪️tests/🏃️slice-run-alone/🟦️.ts`. An unmeasured load refused by the broker fails with the real cause, in en and de, and without "measured 0 MB".
- Backups: `🗑️generated/flight67-backup/plan-unfundable/`.
- The underlying condition is real: the host could give only about 1 GB at that moment, because other programs held memory. The run needs a retry once memory is free.
- `repo capacity status` promoted with SEMIO_REPO_SEAL=promote and exited 0.
- Peer breakage: the `🔁️restart`, `🗣️restart-cause` and `🛡️plan-guard` tests fail on "Slice worker exited with code 1", which now renders as `failed build.resident.slice-worker-exited-with-code {...}`. This is a peer's in-flight message-key edit, unrelated to this fix.
