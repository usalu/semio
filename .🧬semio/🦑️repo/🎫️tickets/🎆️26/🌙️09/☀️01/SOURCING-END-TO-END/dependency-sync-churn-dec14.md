# Dependency sync churn (Dec 14): scoped ensure, progress-aware restarts, peer-written store

## Causes (from `🗑️generated/dec14-launch-2/owner.log`)
1. `dev` gated on `repo dependencies ensure`, which installed and walked every declared scope (~650k ownership operations). Any manifest change anywhere restarted the walk.
2. The ownership walk demands zero manifest state/identity change for minutes; the retry budget (3 inner, 6 outer reexec) was not progress-aware.
3. New evidence: `Input observation anchored at .cache/b/d/m reported a change (its directory roster changed)`. The store's own directory was an observed input: the descriptor capability (`withArtifactRelativeDirectoryV1`) compared the full seven-field identity (size, nlink, mtime, ctime) of the store root, so every peer or own write of a name inside it threw `Original relative directory facts changed`.

## Fixes
- Scope narrowing: `dev playground sourcing ...` declares scopes `.`, `✏️s`, `🌎️hub` in the root command registry; the gate runs `repo dependencies ensure --scope . --scope ✏️s --scope 🌎️hub`. `ensure` accepts repeated `--scope`. The ensure inspection, installer, producer and reader walk the closure of those owners only (`kind:"closure"`), so manifests of other scopes never enter the walk.
- Provision stamp key now includes the declared scopes, so a stamp sealed for some owners never vouches for others.
- Restart budget: a retryable failure that blames a path not seen before in this run draws on `maximumProgressAttempts` (12); a repeat of the same path stays at 3. Cancellation, unresolved sources and custody loss never retry.
- Store directories: new `withPeerWrittenArtifactRelativeDirectoryV1` tolerates size/nlink/times changes of the store root (names added or removed by peers) while still pinning device, inode and mode; entries remain guarded individually. Used for the dependency store roots (storage, generation storage, bootstrap).

## Files
- New: `📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🎯️scopes/🟦️.ts` and `🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}`; `📁️descriptor/🧪️tests/🤝️peer-roster/🟦️.ts`.
- Changed: `🧾️incremental/{🟦️.ts,🧬️schema/🔣️.json}`, `💾️storage/🟦️.ts`, `🧾️generation/💾️storage/🟦️.ts`, `🏗️build/🚀️bootstrap/🟦️.ts`, `🏗️build/⌨️command/📦️dependencies/🟦️.ts`, `🏗️build/🧭️invocation/{🟦️.ts,📥️dependencies/🧪️tests/🔣️.json}`, `🏗️build/🧬️schema/📥️dependencies.json`, `🏗️build/⚙️operations/{🔣️catalog.json,🗜️runtime/🔣️.json,🧪️tests/🧫️fixtures/...help,scoping}`, `🏗️build/🧪️tests/🕸️graph/🚀️dependency-bootstrap/🟦️.ts`, `🎛️commands/🗂️registry/{🟦️.ts,🔣️.json,🧬️schema/🔣️.json,🥾️provision/🟦️.ts,🥾️provision/🧷️stamp/**,🧪️tests/{🟦️.ts,🔣️.json}}`, `🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts`.

## Tests run
`repo test-file` worked (no ledger refusal). Native bun (v1.4.2) used where `repo test-file` reports SKIPPED because the pinned python is absent.
- scopes fixture (JSON + Python oracle, 5 tests): 5 pass / 0 fail.
- peer-roster: 4 / 0. registry: 77 / 0. stamp+provision: 13 / 0 (new scope test included).
- incremental (native bun): 20 / 0. dependency-bootstrap: 3 / 0. operations: 22 / 0, requirements 1 / 0.
- storage: 47 / 0. producer (native): 2 / 0. workspaces churn 7 / 0, closure 5 / 0.
- reading suite: 61 pass / 26 fail. First failure: ready text binding `sourceDirectory` (`.../s/node_modules` expected, `.../n/consumer/neutral/node_modules` received) in the all-scope barrier test, which my change leaves on `{kind:"all"}` unchanged; the area (adopt, lock-sync, native system, retirement) is being edited concurrently by others. Not verified against HEAD (no stash allowed).
- Not run: `🗂️workspaces/🟦️bun/🧪️tests/🟦️.ts` (SKIPPED, python), Rust ingress tests.

## Open
- In-walk absorption of in-scope manifest churn (identity-only or ownership-projection-equal edits) in `🗂️workspaces/🟦️bun/🟨️.cjs` is not implemented: it risks the exposed-report contract tested in `🌊️churn`. In-scope edits still restart, now with a larger, progress-aware budget over a much smaller walk.
- The 26 reading failures need an owner check (above); closure-walk shas equal to all-walk shas are asserted by design only.
- Typecheck (`repo typecheck` on 5 changed files, 130 files checked) had produced no result after 10 minutes (fleet shared lease); log `🗑️generated/scopes-typecheck.log`, left running. Type safety is covered only by the passing bun test runs.
