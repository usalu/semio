# Warden kills inside-grant jobs under ample RAM (awdn23)

## Root cause
- `pressure` of the host sample is the worst of OS level, PSI stall, available, compressed, swap. PSI stall from an unrelated compile reads `critical` with 9.3 GB available.
- In `decideHostMemorySafetyV1`, critical pressure makes the swap ceiling live (`active`) and `short`, so stale swap above 40 percent reached danger (`swap-ceiling`); a sustained swap-out timer gave `swap-churn` the same way.
- Victim order only protected in-grant jobs while the others could not clear the deficit; once cleared, every in-grant job that cannot be suspended (a script) was a candidate and ended.

## Fix (schema-first)
- Schema `🧬️schema/🔣️.json`: new `memoryAmpleAvailableBasisPoints: 4000`; type key added in `🛡️warden/🟦️.ts`.
- `🌊️pressure/🟦️.ts`: `memoryAmpleV1` (available at least 40 percent of physical).
- `🪓️memory-safety/🟦️.ts`: while ample, host pressure is treated as normal and the swap-out timer is ignored, so swap and backing ceilings end nothing (compressed ceiling stays). A subject inside its grant is skipped unless it can be paused or the host is dire, so the over-grant or ungranted one goes first.
- Oracle `🧪️tests/🪓️memory-safety/🐍️.py` mirrors both rules; JSON fixtures: 3 new cases (ample + swap ceiling + critical => nothing; hog over grant + small in-grant => hog; ungranted small vs in-grant big => ungranted). Assertions in `🟦️.test.ts`.
- No new user text, so no en/de message change. All TS: no `repo-mcp:install` needed (seal promote only).
