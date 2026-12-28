# 🚦️ The new native binary: what you decide

**What changes for the others.** A new machine (1) refuses to *send* a write without a base over another machine's version (bytes to `lost/`, head restored), (2) records and shows when a received base-less write drops lines another had added, and keeps the old content in `lost/`, (3) keeps unpublished edits it used to overwrite, keeps ordered restores across restarts, holds bulk deletes, and (4) respects the `native` hold before promoting or adopting.
**What it cannot do.** Protect against old machines: they ignore holds and can still replace published work anywhere. The protection is complete only when every sending machine is new.

**Risks.** Rust changes of today are not yet compiled or tested (waiting for the compiler slot). More writes are held, so more conflicts to resolve by hand at first. The show-what-was-dropped record may be noisy (about 90 a day across the fleet on last week's data) and only works for history the running daemon has seen.

**Staged rollout.** The control point is the *promotion marker*: without it no machine adopts, old or new. An install only publishes.
1. **One** (this Mac): explicit install. Its origin stays off the `native` release list, so it never promotes itself. Watch a day of normal work.
2. **A few:** explicit install on two or three Macs. No `promote`, no landed flight.
3. **All:** add origins to the release list, then one explicit `promote`. New and old machines of that platform adopt it. Linux needs its own build and promotion.

**Back.** Before promotion: put the previous binary back on the installed machines (kept copy; no one else is affected). After promotion: `withdraw` the record, which stops new adoptions and is staged over by the previous promoted one; records older than 7 days are not offered, so keep the old binary.

**How long.** Waiting times built into the daemon: 30 min running before a promotion, 5 min between looks, then 30 min uptime and 10 min quiet before a takeover, so a fleet step takes about 45 minutes after `promote`. Build and self-test time: not yet measured; it follows with the report on the built binary.
