# ⏳️ Pace of the native healer (prepared, not compiled, not applied)

**Apply** (turn 7): after `replica-status/port.py --write` and `replica-idle/replica-idle.patch`, `git apply healer-pace.patch`. It was made on the live tree plus those two, and `git apply` reproduced the work copy byte for byte. Not checked against the turn-2 patches.

**Cause.** `Updater::check` removes a retryable failure when it reports it, and the next tick (heartbeat, 5 s) starts `native::build` again. Nothing remembers that it failed.

**Change.**
- `🏃️daemon/⏳️healer`: record `<worktree>/.cache/f/native-healer.json`. After a failed build the same digest waits 60 s, doubling to 1 h (daemon schema `Pace`, `Healer`). Another digest or a success ends the failure pause. It survives a restart. A clock set back cannot pause longer than the cap.
- Capacity refusal is "later": 10 min, the failure count stays. This pause holds for every digest, as missing memory has nothing to do with the sources. The builder gets `SEMIO_CAPACITY_REFUSAL_FILE` (`native/build.refusal.json`); the capacity gate now writes `{"kind":"deadline"}` when a bounded wait ends (before: only `unreachable`). No text is matched.
- Sync off: no local build. A sealed binary offered by the store is still fetched.
- `repo replica status`: `healer` in JSON and one line in English or German (sync off, failed, later, due).

**What the sync switch is documented to mean.** "Reads the closed machine-local sync switch"; its text says shared files stay as they are on this machine until it is turned on, an off machine writes no code snapshot and is no canary. Nothing says anything about the self-update. Holding the local build is therefore a decision (accepted by the coordinator), not a documented intent: the machine publishes nothing, so a build of its own drifting sources helps nobody until sync is on again, and it starts then.

**Limits.**
- The deadline row is written by the `repo` that `build.json` calls (here `~/.local/bin/repo`). Until that binary contains this change, a refusal counts as a failure (doubling pause, still no tight loop).
- A new digest ends the failure pause: on a machine where Rust sources change often, each new digest may build at once.
- The store is still asked on every tick.

**Checked:** Python oracle agrees on the seven timelines; all JSON parses. **Not checked:** nothing Rust was compiled or run (healer, updater, native and status tests are new or extended), nor the TypeScript and Bun tests that read the verb cases or schemas.
