# 🙋️ What only you can do, 27 December 2026

Ordered by gain. Nothing here was done or started.

1. **g1-m04 (Linux, 12 cores): please do NOT restart it yet (changed at 07:06).** An earlier version of this list asked you to restart its replica service. Its old code published four native programs by itself on 22 and 23 December, and such programs approve themselves after 30 minutes. First the gap has to be closed that lets a machine publish a program although native installs are on hold. We tell you when it is safe.
2. **g1-m13 (10 cores): switch it on or connect it to the network.** Neither of its known addresses answers.
3. **g1-m12 (10 cores): tell us whether you are repairing it.** Its sync was switched off this morning and g1-m03 sent it a `rebaseline` at 04:20 our time. We leave it alone. If nobody is working on it any more, this switches it on again; it first resets the machine to the fleet's state, so only do it when nothing unpublished on it matters:
   ```bash
   repo fleet mesh call g1-m12 sync-on
   ```
4. **g1-m05 (Windows, 16 cores): decide whether it should take part again.** It is back on the network, but its sync has been off on purpose for more than four days. It also has unfinished publications (6.9 MB journal) and a reset waiting, so look at its unpublished work first:
   ```bash
   repo fleet mesh call g1-m05 lost
   ```
5. **Disk space.** Free now: m06 7 GiB, m15 10 GiB, m12 11 GiB, m22 12 GiB, m05 12 GiB. The automatic collectors find nothing more there. Large folders that look like yours (sizes from the machines' own count; copies that share space can be counted twice):
   - m15: `~/.frz` 50 GB, `~/.frz-native` 5 GB
   - m12: `~/Library/Caches` 109 GB
   - m06: `~/t` 10 GB
   - m02: `~/semio-g1-m02-setup` 10 GB

   Please look inside before you delete anything; we do not know what they hold.
6. **g1-m01: `SEMIO_READY=off`.** It takes compile jobs but never prepares itself. Tell us if the switch should stay.
7. **The hold on native installs: leave it for now.** Newly signed programs were suspected of freezing macOS services on the workers, and every Mac may ask once for a permission that has to be clicked. A way back to the previous program does not exist yet. Before a release we need: a freshly built signed program, a tested way back on the hub, and one trial Mac. Batch 7 lets the workers prepare everything else without it.

8. **Host names (small, no hurry).** m02, m07 and m20 (and the retired m19) are all called `Uelis-Mac-mini`, m15 and m18 `Uelis-Mini`; only the number that macOS appends tells them apart, and macOS can change it. On each of these machines, this shows the plan and the one command that needs the administrator password:
   ```bash
   repo fleet hostname apply
   ```

No longer needed: switching the sync on for m03, m06 and m10 (it is on). Corrected at 05:58: an earlier version of this list said that no machines share a host name any more; that was wrong.
