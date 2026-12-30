# 🙋️ What only you can do, 27 December 2026

Ordered by gain. Nothing here was done or started.

1. **g1-m04 (Linux, 12 cores): please do NOT restart it yet (changed at 07:06).** An earlier version of this list asked you to restart its replica service. Its old code published four native programs by itself on 22 and 23 December, and such programs approve themselves after 30 minutes. First the gap has to be closed that lets a machine publish a program although native installs are on hold. We tell you when it is safe.
2. **g1-m13 (10 cores): switch it on or connect it to the network.** Neither of its known addresses answers.
3. **g1-m12 (10 cores): tell us whether you are repairing it. Please do NOT switch its sync on now (changed on 29 December, 05:34).** An earlier version of this list named the command `sync-on` for it. That command first resets the machine to the fleet's state, and m12 holds thousands of edits that were never sent. 8,347 of its files are copied to the hub; files above 1 MB and older versions are not.
4. **g1-m05 (Windows, 16 cores): decide whether it should take part again.** It is back on the network, but its sync has been off on purpose for more than four days. It also has unfinished publications (6.9 MB journal) and a reset waiting, so look at its unpublished work first:
   ```bash
   repo fleet mesh call g1-m05 lost
   ```
5. **Disk space.** Free now: m06 7 GiB, m15 10 GiB, m12 11 GiB, m22 12 GiB, m05 12 GiB. The automatic collectors find nothing more there. Large folders that look like yours (sizes from the machines' own count; copies that share space can be counted twice):
   - m15: `~/.frz` 50 GB, `~/.frz-native` 5 GB
   - m12: `~/Library/Caches` 109 GB
   - m06: `~/t` 10 GB

   Please look inside before you delete anything; we do not know what they hold.

   **URGENT, do NOT delete `~/semio-g1-m02-setup` on m02** (10.7 GB, 71 files, backup of 11 December; still complete when m02 counted it on 28 December at about 18:30). It is probably the only copy of up to 125 of m02's own edits that were never sent again. A clean-up rule of the installed mesh program can remove a folder of exactly this name when the disk is nearly full, and m02's disk is. The fleet's tools cannot reach that folder, so this has to be done at m02:

   First, takes a second. The rule leaves a folder alone that has a `.git` in it (read from the code, not tried on m02):
   ```bash
   mkdir ~/semio-g1-m02-setup/.git
   ```
   Then copy the whole folder to another disk.

   Only these two steps protect the folder. No change we land does: m02 also cleans up by itself with an older copy of the rule that our landings do not reach.
   **m08: files above 1 MB that no other machine has published (29 December, 03:45).** Our tools cannot read files of this size, so they are the only part of m08's unsent work without a copy on the hub. Somebody at m08 can copy them to another disk. The likely real work among them:
   - 4.9 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🎫️ticket.json`
   - 3.9 MB `✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`
   - 3.0 MB `✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json`
   - 3.0 MB `🌎️hub/🧩️compositions/📑️tender/🧩️component/🔣️.json`
   - 2.7 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1998-schema-fields.patch`
   - 2.6 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1991-enclosing-area.patch`
   - 2.5 MB `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🧩️component/🔣️.json`
   - 2.2 MB `✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json`
   - 1.9 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1999-weld-direction.tar.gz`
   - 1.6 MB `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json`
   - 1.4 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1995-document-inputs.patch`
   - 1.3 MB `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗓️change-zone-hourly-comfort/✅apply/🔣️.diff.json`
   - 1.1 MB `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹️clear-zone-hourly-comfort/✅apply/🔣️.before.json`
   - 1.1 MB `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗓️change-zone-hourly-comfort/✅apply/🔣️.after.json`
   - 1.1 MB `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1997-document-fields.patch`
   The complete list (37 files, also logs and lock files): `~/.local/share/semio/m08-too-large-2026-12-29.json` on the hub.
   On the other machines, same reason (all lists: `~/.local/share/semio/too-large-all-2026-12-29.json`): **m06** `🖼️figures/🏛️old-architecture/🦗️nakagin-capsule-tower.gh` (7.5 MB); **m02** `…/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-flow-brep.patch` (1.9 MB) and `.🧬semio/🎓️teaching/proctor-chaos/…/proctor.sqlite` (64 MB); **m12** a font of the pdf plugin (3.8 MB), two components of `🌎️hub/🧩️compositions/🗄️stdio`, the ticket file `landings.md` of FLEET-ONE-MACHINE (2.2 MB). m01: only map tiles and one built file.
6. **g1-m01: `SEMIO_READY=off`.** It takes compile jobs but never prepares itself. Tell us if the switch should stay.
7. **The hold on native installs: leave it for now.** Newly signed programs were suspected of freezing macOS services on the workers, and every Mac may ask once for a permission that has to be clicked. A way back to the previous program does not exist yet. Before a release we need: a freshly built signed program, a tested way back on the hub, and one trial Mac. Batch 7 lets the workers prepare everything else without it.

8. **Host names (small, no hurry).** m02, m07 and m20 (and the retired m19) are all called `Uelis-Mac-mini`, m15 and m18 `Uelis-Mini`; only the number that macOS appends tells them apart, and macOS can change it. On each of these machines, this shows the plan and the one command that needs the administrator password:
   ```bash
   repo fleet hostname apply
   ```

9. **Decide whether the healer may pause useless disk collections (prepared, not landed: `~/.local/share/semio/healer-collect-pause-stage`).** It changes the healer so that, after disk collections on a worker that free less than 1 GiB, it waits 1, 2, 4 and then 8 hours before the next one instead of trying again every hour. Between 28 December, 18:00, and 29 December, 05:33, it would have skipped about 37 of 148 collections (my simplified recalculation from the healers' own record); it would NOT have prevented the reset of m22 at 02:29, because it does not touch restarts and resets.

10. **Decide whether our mesh service may keep waking programs that somebody stopped on purpose (prepared, not landed: `~/.local/share/semio/paused-heal-leaves-deliberate-stops-stage`).** Today it wakes every stopped program of the user after about 25 seconds, by its text also one stopped with Ctrl-Z or held by a debugger. With the change it leaves programs with a terminal or a debugger alone. The price: a Claude session started from a terminal and paused by macOS for lack of memory would then stay paused until somebody continues it. Details: `paused-heal.md`.

11. **Decide whether a healer must look again before it restarts another machine (prepared, not landed: `~/.local/share/semio/healer-looks-again-stage`).** Before it restarts or resets a machine it would read that machine's sign of life once more, and it would give no such order while its own connection to the store is late. Today it would probably have prevented the second restart of m08 at 10:19, when m01 acted on a reading that was 14 minutes old; it would not have prevented the first at 10:07. It does not yet cover a second gap: a healer does not know your switches on another machine; at 10:28 m16 restarted the readiness service of m01, although m01 has `SEMIO_READY=off`. Rust and types not checked yet. Details: `healer-looks-again.md`.

**Tip for everybody on a machine that sends:** if a saved file does not arrive elsewhere within a few minutes, hand it to the sync yourself, in the folder `~/Documents/semio` (one path per line; several in one go leave together). Not on m18 or m08, and without effect on machines that only receive:
   ```bash
   printf '%s\n' 'path/of/the/file' > .cache/f/hints/.mine && mv .cache/f/hints/.mine .cache/f/hints/mine.hint
   ```
   (`repo replica touch` will do the same once the new program is there; the installed one does not know it yet.)

No longer needed: switching the sync on for m03, m06 and m10 (it is on). Corrected at 05:58: an earlier version of this list said that no machines share a host name any more; that was wrong.

**Commands nobody runs without the user's own yes** (they look harmless and are not):
- `repo replica confirm`: approves ALL paused deletions of the machine at once, without asking back. It is no check.
- `repo replica sync on` / `repo fleet mesh call <machine> sync-on`: on a machine whose sync is off (m12, and m05, the Windows machine, since 22 December) it resets the machine first.
- `repo replica sync off` / `repo fleet mesh call <machine> sync-off`: stops sending and receiving; asked for m08, m22 and m02, no answer yet.
