# Disk warden hard handoff restore

A peer rewrite of the controller on Dec 11 00:52 dropped the escalation handoff fix from `disk-warden-escalation.md`. The patch no longer applied by line number, so it was re-applied by hand.

## Changed

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` gets a `hardHandoff` flag.

- It is set when the warden escalates a running job.
- It is cleared when a hard host job starts.
- It is cleared when the watermark is disabled or unreadable.
- It is cleared when the decision level is no longer `hard`.
- While it is set, `compactFirst` is false, so the next pass starts the hard host `cache gc`.

`🧪️tests/🚨️handoff.test.ts` was missing in name only. The test and `🚨️handoff.json` were already present. The test is renamed to "escalated compaction hands off to hard host reclaim". It covers three JSON cases: still-hard, lease-busy (stays pending, then starts) and pressure-ended (no host start). It also runs AJV schema validation and a SQLite threshold oracle.

## Results

- `bun test` on `🚨️handoff.test.ts`: 1 pass, 0 fail, 14 expects.
- `bun test` on the whole `🧹️disk-watermark/🧪️tests` folder: 12 pass, 0 fail, 74 expects, 5 files.
- I did not run the test against the unfixed controller, to avoid breaking the shared live worktree. The earlier ticket notes record that it failed there (expected host, observed compact).
