# mit-bestand lock out of date

Cause: the replica daemon deleted plugin files at 08:05. The lock was rewritten at 08:06 during that window, so it was stale or incomplete for the dependency scope. The manifest and packages were restored afterwards. The packages were never legitimately removed: all 307 workspace entries in `♻️mit-bestand/package.json` have a `package.json` on disk, and the lock workspace keys matched the manifest exactly (no members missing, none extra).

Fix: `timeout 900 repo dependencies lock --scope ♻️mit-bestand` completed ("Store dependency lock complete"). `♻️mit-bestand/bun.lock` was rewritten at 11:25 with the same size (684731 bytes) as before, so the content change is nil or negligible. `git diff --stat` printed nothing.

Verification: `repo run @semio-tech/ui-styling-tokens:generate` no longer reports "out of date" and gets past the lock check into `graph.host.plan`. It then stalled for more than 10 minutes at 0% CPU, with a bun thread in `openat`. That matches the pending Documents consent dialog: the log says the shared fleet store is held by a network-volume consent prompt. I killed the run. Generate has not completed, and it needs the dialog to be answered.

Files changed: `♻️mit-bestand/bun.lock` (regenerated). `🗑️generated/styling-generate.log` is scratch output.
