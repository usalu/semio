# Lane EXC result (2026-12-12, Sat)

## Done
- R1: `gitSharedV1` (TS), `git_shared` (Rust) and the python twin no longer share `.git/refs/codex` and `.git/refs/copilot`. The prefixes live in the boundary schema as new const `GitPolicy.privateRefs` (`🧬️schema/🔣️.json`); TS and Rust read it, the python test twin lists them. Fixture rows added (codex/copilot checkpoints private; `refs/heads/codex`, `refs/codexa` still shared).
- R2: the `.cache/f/index/` contradiction is only a wording gap. The index realm (`.cache/f/index-base`, `.cache/f/index/<path>`) is a set of virtual journal names: never read from or written to disk, published by the stage by design (`indexRealmV1`, bypassed in the replica). `LocalOnlyPolicy.description` now states this exact rule. No code change, no exception list.
- R3: NOT done on purpose. `.gitignore` is the replica's ignore source, but `*.rmeta` is not ignored and two `.rmeta` files are tracked in git (`OS-EXCLUSIVE-STATE-AUTHORITY` ticket); adding the rule would not untrack them and the rule is a producer-side fix. Left for a decision.
- R4: no repack cadence exists in the `🌿️git` module or anywhere in the repo code: `normaliseGitConfigV1` pins `gc.auto=0`, `gc.autoPackLimit=0`, `maintenance.auto=false`, and the local config confirms it. The 12x re-put of one pack comes from outside this code (a human/agent git client or the archivist's skill, or the replica re-publishing the same pack); nothing to reduce, no test added.

## Verified by
- `repo test-file` boundary `🧪️tests/🟦️.ts`: 78 pass, 0 fail (includes the new fixture rows).
- `python3 -I 🐍️.py` boundary twin: 281562 vectors, 0 mismatches.

## Not done
- Rust twin test (`test-rust semio-shared-worktree-boundary::tests::git_shared_matches_fixture`) did NOT run: the repo capacity gate starved the cargo for 30 min (memory) and the call failed with exit 1. The Rust edit (`🛂️policy/🦀️.rs`, `GIT` LazyLock + `"refs"` arm) is written, not compiled.
- Already published `refs/codex|copilot` entries and any packed copies in `packed-refs` stay in the store; the replica will not delete them.

INSTALL REQUEST (EXC): replica daemon code (boundary schema + gitSharedV1) changed; fly after the Rust twin compiles.
