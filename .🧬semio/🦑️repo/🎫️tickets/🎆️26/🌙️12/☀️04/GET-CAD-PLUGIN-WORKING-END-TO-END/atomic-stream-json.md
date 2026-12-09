# stream.json half-written: audit result

- No code writes `stream.json` at runtime. The only matches are tests and the source schema `owned-execution/🧬️schema/📤️stream.json`, which is a checked-in source file (the directory currently holds heartbeat, stdout, consumer and output schemas only, so the file is gone or renamed).
- Replica daemon (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`): `🛬️materialise/🟦️.ts` stages the verified blob in `paths.tmp`, then `replaceTarget` renames it over the target (retry, read-only clearing, displace-aside fallback). The target is never truncated or partly written. State writers (`🟦️.ts` stateWrite, `🧷️packgate`, `📍️relocate`, `📣️conflicts`, `🧩️converge`, `🧷️sidecars`, `🥾️entry` boot) are all temp + rename. `acquireLock` uses `wx` plus a reader that treats an unreadable lock as retry. No fix needed.
- Conclusion: an empty source file in the live tree comes from a non-atomic local editor/agent write (truncate then write), not from the replica or a repo tool writer. Nothing to fix in the replica.
- Promoter side (`🏛️sealed/🔀️partition/📌️retention`) is owned by another agent; not touched. Coordinator reports the promoter inventory was stale after the crash.
- No code change, so no regression test was added.
