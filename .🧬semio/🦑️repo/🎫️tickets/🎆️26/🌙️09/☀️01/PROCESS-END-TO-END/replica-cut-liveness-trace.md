# Replica cut liveness trace — 2026-12-28

## Observations

At 20:02:38 UTC, `repo replica status --local --json` reported native PID 82358 ready, beat age 43 ms. The local `.cache/f/replica-cut.json` and status had wallMs 1798487846637 (19:57:26.637 UTC); the cut contained the local g1-m03 cursor 130:538043. Daemon liveness and cut freshness are distinct. The schema policy is 2,000 ms heartbeat and 30,000 ms freshness.

The closed `repo fleet mesh call g1-m03 log --json` result's service tail reports a turn ending 19:57:36.362 lasting 620,099 ms: publish 544,425 ms, follow 65,153 ms, with 1 published change at 19:56:20.774 and 192 applied at 19:57:26.368. The preceding turn ending 19:47:16.262 lasted 570,741 ms, publish 526,091 ms and follow 30,436 ms. This establishes the publish lap dominates, not which individual operation within it blocked. The next turn was still underway at observation. The mesh gate and local service were not altered.

## Source trace and safety

- `🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs:400–401,430–431,669`: the cut is ticked at the end of the turn, and the marker calls heartbeat only for `publish-file`.
- `🏃️daemon/🩺️report/🦀️.rs:125–156`: `beat` rewrites the last tick's held cursor map with a fresh time. It cannot introduce an absent own cursor or advance any cursor. It is not proof of journal publication or of newly applied source.
- `🔄️engine-refresh/📮️publish/🦀️.rs:112–120,240–269,337`: `publish_paths` judges the round before the publish pass. The per-path `publish-burst` marker precedes metadata, file hash and path history reads; the only current heartbeat marker, `publish-file`, happens later. The burst loop itself does not write source files or append events, although it can update in-memory history/cache. This is a plausible heartbeat starvation point, but timing evidence does not establish that it was the observed inner phase. A single slow hash or history read can itself exceed the freshness window even with a per-path callback.
- `⚙️engine/🦀️.rs:295–329` advances cursors after folding events; separate apply and queued work exist. The last completed cut remains a lower bound while a purely read-only step is running, but a fresh timestamp alone cannot certify all source currently in the worktree is represented by that cut. The offload client `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:120–133` obtains its requested cut directly from the fresh record; pending local edits may not yet be published.

## Recommended next work

Instrument or sample the daemon's current phase using supported read-only facilities to distinguish burst history/hash, publication upload, or another pre-file operation, then establish a schema-level source-readiness contract: a fresh observation must separately express applied lower-bound position and whether local edits through a captured source boundary have been durably published. Never advance an advertised cursor on an incomplete append or partially applied receive. Add bounded progress/cancellation inside individually expensive steps; exercise a neutral language-agnostic fixture covering long read-only work, incomplete append, pending edits, interrupted apply, absent own cursor, atomic record replacement, and an independent implementation oracle. An additional heartbeat at the read-only burst callback may improve liveness only after consumers verify the independent publication boundary; an unrestricted background heartbeat would hide a stuck producer. No production edit or heavy job was performed in this investigation.
