# Plan for the day: compiler volume, second checkout, light MCP server (28 December)

By reading only; nothing here was tried yet.

## 1. The compiler volume is full although the Mac has room (g1-m18-1005, -849)
**Cause.** The volume `~/.l/<checkout>/x/p-16c1dec9` gets its size at birth and never grows by itself. Those born before 22 December have 11.5 GiB; since then 6 GiB for components are planned in (17.5, at most about 15.9). And units of earlier builds are nobody's to clear: a build clears only what it made itself, the unit clean-up runs only with a whole `repo cache gc`.
| Step | What | Size, risk |
|---|---|---|
| 1a, today, no code | on m18 one build with `SEMIO_COMPILER_CHILD_REBIRTH=waiting`: the volume is born anew, larger. Needs about 4 GiB more, deletes rebuildable content, the next build is a full one. Only with the user there and at least 12 GiB free | one command |
| 1b, stage | superseded units in the lane's folder become candidates BEFORE anybody waits | about 100 lines, TypeScript; worst case a rebuild |
| 1c, stage | rebirth by itself when the volume is idle and too small for today's plan | small; published programs in it are gone until rebuilt: only when nobody uses them |
No new native version needed.

## 2. A second checkout cannot build (g1-m18-1226, -904)
**Cause.** The compiler volume hangs on the path of the checkout (`~/.l/<hash of the path>`), dependencies and products lie in the checkout's own `.cache`. Stage overlays manage because they use the first checkout's `.cache` (`SEMIO_MACHINE_STATE_DIRECTORY`).
| Step | What | Size, risk |
|---|---|---|
| 2a, a try | the second checkout gets the same variable: it shares the 28 GB of dependencies and the locks | no code; to be tried on the hub in a small copy first |
| 2b, stage | a checkout may declare whose short root it uses, so it shares the compiler volume too | small, but TypeScript AND Rust: **new native version**; only after 1b, since two then share one volume |
| 2c, later | one set of images per machine, build lanes per checkout | large |
**To watch:** two versions of the tools on one image; the clean-up of the second must not judge the first one's state; if the first checkout is removed, the second loses its images.

## 3. `mcp-light-front-stage`
200 to 600 MB per AI session today, single ones up to 3 GB; the light part 34 MB in the trial with a double. The booking follows the use on live already, nothing has to come before it.
**Measured (memory records, 02:15):** the large process is the Bun part (`dev mcp`), 33 of them in the records, 18194 MB together, the largest 2,988 MB on m15; the Rust server beside it takes 20 to 25 MB. The one on m15 has used 41 % of a core for 14 hours while idle: very likely the look at the publication (`🌉️mcp/🟦️.ts:319`): every 15 s and at every directory event it checks the binary and all models again, without asking whether anything changed, several at once. Shown with a double (5 looks = 5 checks, with the repair 0); not measured on m15. **Its repair becomes a small stage of its own, `mcp-poll-admits-on-change-stage`, before the light front.**
The base is adapted (02:14). Missing: type check, hub check, **a real trial with one session of ours (main session's word)**. Running sessions keep their old server until they are started anew. Everything in the light part is bounded now; a failing preparation is tried again after 250 ms, 1, 4, 16, 60 s and then rests until something changes. It keeps holding the image `products` (component models): letting go needs verified copies with an owner, a stage for later.

## Order proposed
1. Morning bundle. 2. `mcp-light-front` (helps 14 machines). 3. 1b, then 1c. 4. The try 2a. 5. 2b with the next native version.
1a at any time with the user on m18.
