# 📮️ Receiving rule (proposal) and how the binary reaches the others

## Receiving: show what a put drops
**Rule.** When an incoming put has no base and replaces a head of another origin, compare: lines the current head had added over its own base that the new content lacks. If any: **apply as today** (no divergence), copy the replaced head to `lost/`, record a conflict event "put by X dropped N lines of Y", show it in replica status and the dashboard with a restore action.
**Scope.** Text up to 2 MB; not `.git`, `.cache`, locks or generated files. If the head's base blob is gone, compare all head lines and mark the record as approximate.
**Cost.** One or two blob reads and a line diff per base-less cross-origin put only. On last week's data it would have fired on about 28% of them (636 of 2,251 checkable), roughly 90 a day across the fleet: noisy until most senders run the new binary. Work: one verdict in tiers with fixtures for both twins, the apply path, one finding kind with EN/DE text. No protocol change.
**Not covered.** Binary files; lines changed rather than dropped count as dropped.

## Rollout of the native binary (the project's normal way, read in the code; not started by us)
1. An install on one machine builds the binary and **publishes** it to `<store>/v1/native/<target>/` (content addressed, with the source digest; the newest 4 kept, at most 7 days old).
2. A record is adopted only with a **promotion marker**: written by a landed flight (`promote`), or **by a healthy daemon by itself after running it for 30 minutes**.
3. Other daemons of the same target look every 5 minutes, stage the newest promoted record and hand over after 30 minutes uptime and 10 minutes quiet. `withdraw` stops a record.
4. `✋️holds/🔣️holds.json` `native` (reason "macOS grant not settled", released: nobody) holds the automatic build action on fleet machines. **I found no place where the Rust upgrade or promotion code reads it.**
**So:** installing on this Mac can reach the other `darwin-aarch64` machines without any further decision. Linux needs its own build. Who decides: the dev/owner of the fleet (release list of the hold, promotion); this has to be settled before the install, not after.
