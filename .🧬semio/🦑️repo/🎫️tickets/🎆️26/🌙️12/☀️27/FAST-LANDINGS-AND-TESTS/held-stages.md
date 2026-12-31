# ⛔️ Held stages (nobody lands these without the word of the main session)

| Stage | Since | Why |
|---|---|---|
| `self-check-last-schema-stage`, `self-check-catalogues-stage` | 31 December 00:55, worker-readiness | they mend files the self-check of the sync stops at; the syncs would restart on new code, and the silent machines m01, m02, m06, m11, m12, m17, m20 and m22 would probably begin to send old files (reading by change-sets, not tried) |
| every stage that changes `🩹️pending-restores/🧬️schema/🔣️.json` or `🧩️change-group/📖️texts/🔣️.json` of the shared worktree | same | same |

Only three stages hold real mends of the files the self-check stops at (change-sets, 81 copies looked through): `self-check-catalogues-stage`, `self-check-last-schema-stage`, `set-joined-CHECK-stage`. The others carry the faulty form; they stay held all the same.

NOT held: `set-gate-3-stage` (ba590efb…, 23 files). Tried by change-sets in a closed copy: the self-check fails at the same first fault and in the same eight files with and without it; it holds nothing native and restarts no sync (by reading), only build roles after 300 s of quiet.
