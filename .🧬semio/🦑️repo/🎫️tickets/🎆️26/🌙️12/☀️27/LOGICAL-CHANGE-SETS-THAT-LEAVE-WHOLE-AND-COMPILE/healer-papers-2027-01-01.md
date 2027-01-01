# 🚑️ The healer: papers for the user's decision (draft, 1 January 2027, 06:12)

## What it does to people's work (read and counted)
- Three of its actions put a reset marker on a Mac: `rebaseline`; `direct-restart` with mode `rebaseline`; `direct-restart` with mode `adopt-store` (the boot stage writes the marker in both modes, `🛟️supervisor/🟦️.ts:580`, `🥾️entry/🟨️.mjs:944`).
- While the marker is there, an own file older than it is replaced by the shared version or removed from its folder as soon as the Mac has caught up. Unsent work is not asked for. The text goes to `lost/`.
- Completed orders 17 to 31 December: 272 `rebaseline`, 873 `restart-wedged`. `direct-restart` since 27 December: m04 165, m13 148, m05 134, m12 4.
- Harm shown: g1-m22 (29 December, 65 files with lost lines), g1-m15 (29 December, 101 texts set aside). g1-m08's reset of 28 December is still open.

## What is to be switched off
`rebaseline`, `restart-wedged`, `direct-restart` (one file, `🚑️healer/🧬️schema/🔣️.json`). The stage of 29 December (`healer-no-rebaseline-stage`) lacks the third.

## ~~(a) Do running healers take the new value over? NO (read, 1 January, 06:25)~~ (struck: wrong)
- ~~The rules are imported once, when the healer starts (`🟨️.mjs:12`, `:24`).~~
- ~~The sync starts a healer anew only if the sum of its ENTRY script changed (`sidecarClaimVerdictV1`, `entryMatches`), and the rules lie in another file (`🧬️schema/🔣️.json`).~~
- ~~**So a stage that changes only the rules does nothing until each healer starts anew for another reason.** The stage of 29 December is of that kind. The new one has to change `🟨️.mjs` as well, in the same landing.~~
- ~~Macs that do not receive (silent, paused) keep their old healer, and it can act on others. So the lease pause stays necessary until every healer that runs is the new one; `startedMs` and code in the published records show it.~~

**Corrected (1 January, read; file set recomputed):** YES, with one condition. `sidecarEntryHashV1` sums the entry script and every file it imports by a relative path, the rules (`🧬️schema/🔣️.json`) among them. The healer runs from the daemon's code, and the daemon's code digest covers these files, so a daemon that adopts the change restarts and starts the healer anew. A rules-only stage therefore works too, the one of 29 December included. A Mac that does not adopt new code (silent, paused, failed self-check) keeps its old healer, so the lease pause stays necessary until every running healer is the new one.

## (b) In its place (to be written)
1. A bell: worker-readiness' guard rings since 1 January, 03:28:45, when a sync is silent for ten minutes. It runs in one session; it has to become part of the fleet's own checks.
2. A restart only after everything unsent is secured: list, secure, then `restart-replica` (since 27 December such plain restarts were followed by 0, 1 and 4 set-aside texts). Never a reset.
3. With the second sync program a reset from outside no longer takes unsent work. Then the healer may reset again on Macs that run it, if the user wants that.
