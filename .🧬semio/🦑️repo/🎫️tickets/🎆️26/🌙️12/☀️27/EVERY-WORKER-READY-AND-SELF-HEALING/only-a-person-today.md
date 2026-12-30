# 🙋️ What only a person can do today

29 December 2026, 08:50. In the order of what can be lost first. Everything up to 1 MB that we found on these machines is copied to the hub; the rest needs somebody at the machine.

**One command for "large files" (points 2 and 3).** It only reads and packs every file above 1 MB written since 10 December into one archive on the desktop; build output is left out. It can take several minutes. Then copy the archive to another disk.
```bash
cd ~/Documents/semio && find . \( -name .git -o -name .cache -o -name node_modules -o -name target -o -name dist -o -name '⚡️cache' -o -name '🗑️generated' \) -prune -o -type f -size +1048576c -newermt '2026-12-10' -print0 | tar -czf ~/Desktop/large-files.tgz --null -T - && ls -lh ~/Desktop/large-files.tgz
```

1. **m02, one second, please first:** the folder `~/semio-g1-m02-setup` is probably the only copy of up to 125 edits, and a clean-up program can delete it when the disk is nearly full (13 GB free now). This keeps the clean-up away; afterwards copy the folder (10.7 GB) to another disk.
   ```bash
   mkdir ~/semio-g1-m02-setup/.git
   ```
2. **m08:** 37 files above 1 MB lie only there, 15 of them probably real work (norm plugin, tender, ticket patches), and the machine is in a reset that moves new files out of their folders. Run the command for large files.
3. **m03:** 26 drawings of the staffage catalogue lie only there, and a reset has already moved files away there once, on 27 December. Run the command for large files. The same on **m02, m06 and m12**, where fewer such files lie (among them a drawing of 7.5 MB on m06).
4. **m12:** its sync is off and thousands of its edits were never sent. Please do NOT switch the sync on; tell us whether somebody is repairing the machine and whether it should take part again.
5. **m05 (Windows):** its sync has been off on purpose for days, and it has unsent changes and a reset waiting; nobody has saved anything from it. Look what is there, and tell us whether it should come back:
   ```bash
   repo fleet mesh call g1-m05 lost
   ```
6. **m13:** nobody has reached it for 3.6 days, and its unsent work has been saved by nobody. Tell us BEFORE you switch it on or connect it, so that we can copy first.
7. **m04 (Linux):** it refuses our key. Please do NOT restart it; tell us who can sit down at it.

**A yes or no we need, no walk:** may the healers of other machines be paused? Either for the twelve endangered machines, or only for the one machine that is being changed (both variants: `rollout-plan-sync-program.md`).

**g1-m04 and g1-m13, when they come back (29 December, 14:20):** both are off. m04 holds the old state of several plugins and has already put it over newer work once (norm, 20 December, 11:33 to 13:07). If it starts with the old sync program it may do so again. So: when either Mac is switched on, tell the main session first, before the sync there has run for a minute. m13 has work nobody has a copy of; my watcher fetches it at its first answer.
