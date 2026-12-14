# result-bow (12/12)

## Writer
- `📋️build-owners.json`: g1-m13 put ffc727dd (05:05:16, 2390479 bytes) with base 041aa5fd (g1-server head 04:36, 2516789 bytes). Not a generator and not a peer read-modify-write: it is part of a mass republish of ~1843 non-git paths by g1-m13 between 05:04 and 05:13 (old binary 5b809c52; machine had been out of the mesh ~9175 min, `supervisor-restart.json` ordered by heal-g1-m14). Its tree equals an older state (git HEAD for most paths); puts carry a correct base so receivers accepted them as new heads. No git reset/checkout trace in m13 ready-log/service-failure files (only unrelated macOS EPERM and store-receipt messages); cause on m13 is the stale-tree republish after re-enrolment, not a log-visible git command.
- Last good head: 041aa5fd (5580 owners); m13 version 5285; peers then added 28 and later edits (3 current-only entries vs prev: @semio-tech/ui-tui-charts-laws-rs, semio-dashboard-journeys, semio-framework-repo-cargo-request have no manifest yet on disk; not mine, left).

## m13 burst classification (1843 paths, `bow-tools/full.json`)
1261 older historic content, 208 content never seen before on the path but over a newer head (git-HEAD style revert), 372 paths with no earlier head (kept), 1 resurrection over delete head, 1 delete over put head.

## Restoration
- 1235 files restored from store blobs to the pre-burst head, 1 resurrected file deleted, 235 skipped (mostly already restored by PBR/coordinator or edited since).
- 11 files had later peer edits: three-way merged (git merge-file, base = m13 content, other = pre-burst head, ours = current), all clean: root Cargo.toml, 🧰️framework/Cargo.toml, xlsx Cargo.toml, manifest-app-surface 🦀️.rs, 2 schema-document-index json, repo-cargo native schema json, pool 🦀️.rs, hooks 🦀️.rs, decision queue 🦀️.rs. 4 more were already at prev.
- `📋️build-owners.json`: 270 owners from head 041aa5fd re-inserted in place (original neighbour order), current-only peer entries kept; now 34060 lines, 5583 owners, valid JSON, all 270 restored manifests exist. Workspace Cargo.toml members lost in the same burst are recovered by the merges above.
- Union-of-crates check: owner entries are per project.json (packages []), so a Cargo.toml name scan is not meaningful (1315 crates have no own owner by design); the pre-burst head is the authority.
- No generator rewrites this file (vite build-owners 🟦️.ts only reads), no tool fix needed.

## Recommendation
Keep g1-m13 retired until its tree is wiped and re-enrolled with the current binary; a machine out of the mesh >6 days must resync from the store before it may publish. Receivers should refuse puts whose content hash equals an older head of the path when the writer has not observed the base content (same class as m14/RVT stale guard).
Actions: bow-actions.md. Tools: bow-tools/.
