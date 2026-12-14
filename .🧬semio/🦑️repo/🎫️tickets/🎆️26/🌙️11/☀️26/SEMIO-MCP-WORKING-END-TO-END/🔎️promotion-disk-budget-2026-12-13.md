# Promotion blocked: "partition state belongs to no store" (2026-12-13)

## Source
Text key `machine.policy.orphan` (ledger `📖️texts/🔣️.json`), thrown by `readMachinePolicyV1` in `⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts:45`: every partition of the enforcement budget policy must be owned by exactly one store of the machine policy.

## Root cause (code/policy drift, not state)
- Live `🔒️enforcement/📦️budget/🔣️policy.json` declares partition `state` (`.cache/b/s`) and `diagnostics` hostSharePercent 1 (a live edit, newer than both commits; the TS type already lists `state`).
- Live `🎚️machine/🔣️policy.json` was the HEAD~1 shape (no `state` store, diagnostics weight 95). HEAD added the `state` store (47 bp, diagnostics 48 bp).
- Mixed tree: budget has `state`, machine has no store for it, so every bun suite importing `machinePolicyV1()` threw at load. `.cache/b/*` images and ledgers were not involved (`.cache/b/s` does not exist yet).

## Fix
Three-way merge `git merge-file -p live HEAD~1 HEAD` on the machine policy: live now equals HEAD (state store 47 bp, diagnostics 48 bp, weights sum 10000). Backup: `🗑️generated/flight67-backup/disk-budget/machine-policy.json`. No state hand-edited.

## Verification
- `bun test ./…/🎚️machine/🧪️tests/🟦️.ts`: 15 pass, 0 fail.
- `bun test ./…/🔒️enforcement/📦️budget/🧪️tests`: 3 pass.
- Not run: `repo run`, `repo test-rust`, promotion (coordinator build running).

## Notes
- The promotion's failing suite list is the split `semio-os-mcp::reading_a_missing_artifact_is_not_found_for_every_sub_resource`; retry promotion once the coordinator build is done.
- Untracked `🎚️machine/🧪️tests/state-store.json` (weight 95) is unreferenced; left untouched.
- `.cache/b/p` image (recreated Dec 13 07:16) is consistent with its `image.json`; no repair needed.
