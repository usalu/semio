# Snapshot lane collision: root cause and fix

## Symptom
Every `repo cargo ... check` ended `exit 75` after "Another process kept editing `<lane>/.storybook` while this command read it (it vanished)" (6 of 6 restarts, each 4 snapshot attempts).

## Hypothesis refuted: lane exclusivity
Lanes `repo`, `repo-2`, `repo-3` each had a `.lock/owner` naming a live pid (79745, 78274, 81884) and each command child ran with its own `SEMIO_WORKSPACE_ROOT=/Users/ueli/.l/3f08/s/<lane>`. `repo-3` was populated by `cp -cR main` under its own lock while readers used other lanes. `main` is only mutated under `main.lock`. No two commands shared a lane and no reader walked a lane under population.

## Root cause: the snapshot omitted a tracked source folder the build reads
`.storybook` (26 tracked files; `📖️stories` is hand-written source, not generated output, and is not ignored) sits at the checkout root. The snapshot policy (`📸️snapshot/🔣️.json`) copied only `🧰️framework`, the Rust root `✏️s` and root files, so no lane ever contained `.storybook`. Framework code imports it by relative path (`🏗️build/📖️storybook/🧰️preparation/🕸️engines`, `🎛️commands/🛠️dev`, `🎛️commands/✅️verify/🎨️storybook-freshness`) and reads it as a directory (`🎨️styling/📇️source`). The source capture of the build child (phase `source.capture`, running on the lane root) found it missing inside the lane, reported it as a concurrent edit ("vanished"), retried on new snapshots that were identical, and exhausted every layer. The error text blamed "another process" although nothing edited anything: the file was never in the snapshot, so retrying could never converge.

## Fix
- `📸️snapshot/🔣️.json`: `roots` now lists `.storybook` next to `🧰️framework` (the land overlay already did). Enumeration, journal filtering (`snapshotInClosureV1`) and lane refresh all read this one list.
- `📸️snapshot/⏩️advance/🟦️.ts`: the persistent `main` snapshot records `closure` (sha256 of roots, Rust roots, excluded segments, heavy members) in its state. A state built for another closure, or a state without the key, forces a full verification, because the journal only names paths that changed and a root added to the policy would otherwise stay empty until the 30 minute full check. Verified live: `main` now holds `.storybook` and the key.
- Existing lanes `repo`, `repo-2`, `repo-3` refresh from the `main` changelog on their next acquire (the full verification lists `.storybook` as changed).

## Tests
- `📸️snapshot/🧭️closure/🧪️tests/🟦️.ts` with case JSON `🔣️.json` and independent Python oracle `🐍️.py`: closure membership of 12 paths, equal for TypeScript and Python; and a law that every tracked folder the framework (non-test) imports by relative dot-folder path is inside the snapshot closure.
- `📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`: a state for another or without closure is verified in full even when the journal is quiet and picks up `.storybook/main.ts`.
- `repo test-file`: closure 2 pass, advance 15 pass, snapshot 19 pass.

## Not changed
Lane leases and atomic population were already correct, so no change there. Other top-level folders (`🌎️hub`, `🎓️teaching`, ...) are not imported by framework code by relative path (the law covers dot folders only); if one is, the law test names it.

## Follow-up: `main` stopped advancing at 11:12
- The closure-hash full verification was not the cause: `main` reached generation 5 at 11:16 with the new `closure` key.
- Cause: the replica daemon (pid 60325, origin g1-m07) had wedged at 09:53 right after `store-unreachable ... stalled` (idle loop, no log, `health.json` frozen, SIGTERM ignored, `status`: last event 9061 s ago). Its journal segment stopped at 08:47, so the snapshot, which advanced only from that journal, saw none of the later edits (`cacheWorkspaceV1` in `♻️reset/🟦️.ts`).
- Daemon: killed with SIGKILL; the boot supervisor (pid 60053) restarted it as pid 8462, still in phase `open` at the time of writing.
- Root fix in the snapshot: the journal is only a shortcut. `incremental.fullVerifyMinutes: 30` became `fullVerifySeconds: 10`, so a journal that stops publishing without ending can freeze the snapshot for at most 10 s (a listing of the 44.6k files costs about 2.7 s). Test: `⏩️advance/🧪️tests/🟦️.ts`, "a journal that stopped publishing never freezes the snapshot".
- Verified: `main` now contains `cacheWorkspaceV1` in `♻️reset/🟦️.ts` (2 occurrences, equal to live).
- Open, not in this area: `♻️reset/🧪️tests/🟦️.ts` fails 6 tests with `undefined is not an object (evaluating 'environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT')` from line 98 of `♻️reset/🟦️.ts` (edited live at 11:16 by another agent; `environment` is undefined where tests call it).

## Follow-up 2: Cargo workspace members outside the hand-listed roots (hub)
- Gap: `🌎️hub` (and `🎓️teaching`) were not snapshot roots, so a Cargo path dependency such as `🌎️hub/🧩️compositions/✒️writer/📦️packages/🦀️rust` had only a copied `📋️project.json`-level residue and no `Cargo.toml`.
- Fix: `snapshotWorkspaceRootsV1` (`📸️snapshot/🟦️.ts`) derives the top-level source roots from the manifests: the root `Cargo.toml` and every first-level `Cargo.toml` are read, then every workspace member (wildcards listed), path dependency and nested manifest, transitively. `snapshotEffectiveLimitsV1` adds them to the declared roots; the listing, the journal filter and the closure key read that one set, and the persistent state records `workspaceRoots` (recomputed at every full verification, at most 10 s old).
- Tests (`🧭️closure/🧪️tests/🟦️.ts`): a fixture workspace (members, wildcard member, path deps, `[lib] path`, an unrelated manifest) against a Bun TOML oracle; and a law over the real checkout: every workspace member / path dependency reachable from the root and first-level manifests has its `Cargo.toml` and `src` in the listing (Python 3.9 has no TOML parser, so the oracle is Bun's).
- Verified live: `main` now holds `🌎️hub/🧩️compositions/✒️writer/📦️packages/🦀️rust/Cargo.toml`, `workspaceRoots` = hub, teaching.
- Observation: `🚉️land/🔣️.json` `heavyMembers` is now `["node_modules"]` (no `🔌️plugins`), so `✏️s/🔌️plugins` (123k files) is in the snapshot (172,850 files in total); another agent's change, not mine.
