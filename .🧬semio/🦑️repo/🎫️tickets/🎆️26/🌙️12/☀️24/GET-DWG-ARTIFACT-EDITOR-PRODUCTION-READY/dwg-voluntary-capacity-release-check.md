# Voluntary capacity release check

No supported operator CLI was identified that voluntarily releases an active peer's grant while preserving its work and the warden. The exposed capacity operations are run and read-only status; scheduler cancel stops the target job and is outside this scope. Source search of repo command owners found no capacity release/reclaim/yield/pause command.

The existing broker itself accounts for idle grants: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:364–401 computes idle charges and reclaimability under its policy. The growth-loan owner 📏️decision/⛓️growth-loan/🟦️.ts:9–16 identifies bounded idle grants for its specific stalled-growth case. These are owner-controlled automatic decisions, not an operator command to surrender an active service reservation; no claim is made that either applies to the present queue. The grant's own lifecycle releases its reservation as its work ends.

A read-only capacity status sample reported 4,049 MB available, floor 3,276 MB, headroom −507 MB, 10 running grants, two waiters, pressure warn and warden guard/enforce. Values are transient and may differ from the earlier danger-swap sample. No process, grant, cache or policy was altered.
