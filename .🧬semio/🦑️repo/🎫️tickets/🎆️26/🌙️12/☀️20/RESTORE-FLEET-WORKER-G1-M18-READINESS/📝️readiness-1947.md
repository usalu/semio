# Readiness at 19:47 UTC

On 2026-12-20, `repo fleet why-not-ready g1-m18` exited 1 and reported work in dependencies with the retained green-adoption fault. The local readiness state still recorded native attempt 417 as `source-transient`, with the next retry scheduled for 20:02:52 UTC. The stage label in the fleet summary and the local failure stage differ, so neither should be substituted for an actual successful native completion.

The installed launcher's `current.json` references `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo` as its source; the corresponding directory was absent at this observation. The retained generation itself exists separately under `~/.local/share/semio/repo/g`. The missing source path does not by itself prove the active launcher is broken or that an acceptable replacement exists.

The replica process remained alive and checkpoint generation 3543 recorded 21,817 queued rows. It is still applying work; no daemon restart, signing-policy change, or source overwrite was performed.
