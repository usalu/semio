# Worktree Wipe Incident, December 8, 2026

## What happened
Shortly after 08:04:45 CET a subagent working on the overlay placement ran a chained shell command. A `sed` call failed on an emoji path, which left a variable unset. The trailing `rm -rf "/Users/ueli/Documents/semio/$D"/*` then expanded to `rm -rf /Users/ueli/Documents/semio/*`. That deleted every top-level entry except `.git`, `.cache` and `.🧬semio`. The replica daemon published the deletions from origin `g1-m06` to the fleet.

## Immediate restore
The agent cloned the tree back from the snapshot lane `~/.lv/o/3f08/s/repo-2`, captured at 08:04:45. Edits from any origin between that capture and the wipe were overwritten by the older restored content, which replicated fleet-wide. `node_modules` and 1,507 other symlinks pointed into the lane afterwards. They were retargeted to the checkout, 134 + 1,373 links.

## Containment
- No promotion went through during the window; the sealed implementation `02c6f9617ce3` stayed in place.
- The Sourcing launch `cutm`, started on the recovering tree, was stopped.

## Recovery
The replica journal still holds every event and its blob. A recovery agent reconstructs the newest pre-wipe version of each affected path and restores only versions that are newer than what the snapshot put back. It does a dry run first, uses no deletions, and verifies hashes. Plan and results: [wipe-recovery-plan.md](wipe-recovery-plan.md).

## Prevention
- Agents never pass a variable-built path to `rm -rf`. Scripts use `set -euo pipefail`, check that the variable is non-empty, or use explicit absolute paths in a Bun script.
- A clean long-term fix is a guard in the replica: it refuses to publish a burst that deletes most of the shared tree from one origin, and holds it for confirmation. Built: see [replica-mass-deletion-guard.md](replica-mass-deletion-guard.md).
