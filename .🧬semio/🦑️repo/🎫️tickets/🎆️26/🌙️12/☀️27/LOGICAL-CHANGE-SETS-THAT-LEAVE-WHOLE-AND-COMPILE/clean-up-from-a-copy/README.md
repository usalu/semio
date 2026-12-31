# 🧱️ What a clean-up started in a copy reaches (30 December)

Run only through `../closed-box.sh`. `proof.ts`: live's whole `gc` from a checkout below `.cache/scratch`. `overlays.ts`: the overlay collectors alone.

## Whole `gc` from a copy
Took a footprint log (9 days) and a `semio-` folder (8 days) from the shared temporary folder. The three overlays stayed in that first run only because the box refused `mount`; that says nothing about their safety. See below for the real rule.

## Which rule keeps stage overlays (`~/.l/<id>/`)
| Path | Goes | Stays |
|---|---|---|
| regular (`land-overlays`) | last write more than 72 h ago **and** not one of the two newest | everything else |
| disk emergency | last use more than 10 min ago, as many as the need asks | held writer lock, living agent session, a mount, the newest ones the caller spares |
| both | - | `pool-<n>`, `warm-<n>` |

Shown: 73 h and 300 h taken, 71 h kept; in the emergency 18 min taken, 3 min kept, 300 min kept because another process held the lock. `repo stage` holds that lock from before the overlay is laid until its end (`🎭️stage-run/🟦️.ts` 281 to 303), so a long quiet run is safe. Files found nowhere else are rescued to `~/.l/.r` before.
Stand-in: "nobody has it open".
