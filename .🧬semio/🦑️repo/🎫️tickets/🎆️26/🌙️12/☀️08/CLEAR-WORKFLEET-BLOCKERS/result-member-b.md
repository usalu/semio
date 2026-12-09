# result-member-b: "Cargo workspace member has a missing or duplicate name" (g1-m17 repo-mcp, g1-m06 native)

## What failed
- Worker g1-m17 stage `repo-mcp` (`repo run repo-mcp:install`, 54 attempts) and g1-m06 stage `native` fail with
  `Native Cargo owner preparation failed ... Cargo workspace member has a missing or duplicate name:
  🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/Cargo.toml`.
- Only these two origins carry the string (grep over all `origins/*/ready-log-*.txt` and `service-failure-*.txt`); both name the same manifest.
- Producer: `membersPlan` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` (line ~200),
  reached from `publishMembership` <- `preparedPair` (`🛠️preparation/🟦️.ts`). It throws when a manifest in the owner walk has no `package.name`
  or the name was already seen; the error names the manifest that is second in sorted order.

## Findings
- The offending manifest is a valid, untracked, brand new package (`name = "semio-framework-repo-cargo-request"`, dir created 05:02 on 12-08).
  It was MOVED from the tracked location `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/` (still in HEAD, same package name).
  Sort order: `🏃️process/...` < `🏗️build/...`, so while both copies exist the `🏗️build` copy is reported as the duplicate. This matches the message exactly.
- The old location is gone from disk now. There is no other manifest with this name (greps over tracked + untracked + `.cache` found only the new one);
  `.cache/b/r/m/u/sealed/*/` still holds old copies under `🚪️launcher` but those are sealed implementation archives, not walked by the owner walk.
- Root `Cargo.toml` lists the new path as member (line 753); dependents `repo-cli` and `🎛️commands/🧩️os` already point at the new path. No stale member path, no taxonomy registry edit needed.
- The owner workspaces are derived from the live tree (walk of `members` globs + `Cargo.toml` leaf check), not generated state. No other collision exists.

## Verification on the live tree (12:00 CET)
Scripts in `🗑️generated/member-b/` (probe*.ts, not deleted per brief; logs only):
1. `discoverCargoWorkspaces` + `cargoWorkspaceMembers(root, owner)` for every discovered owner: all OK (root `.` = 849 members).
2. Same with every `(ancestor owner, within=descendant owner)` pair (the `foreign` branch of `publishMembership`): all OK.
3. `publishSelectedCargoWorkspaceMembershipV1(root, owner, "check", owners)` for every owner (exact call of `preparedPair`): 0 errors, all `false` (membership current).
So the error does not reproduce on the current tree: the root cause was the transient double presence (old + new location) during the package move, and it is already healed by the move completing.

## Not verified
- `repo cargo ... -- metadata` is a manifest query and skips owner preparation. `repo cargo -- check -p semio-framework-repo-cargo-request --jobs 1` aborted with an unrelated churn error
  ("pinned partition ... holds no kernel for ...🦀️cargo/🟦️.ts ... Start the command again", i.e. peers editing that file).
- `repo run repo-mcp:install` (the real stage command) got past owner preparation start but was still waiting for the exclusive cargo product lane held by the coordinator session; no final result seen.
- g1-m17 `ready.json` was still `backoff` (last failure 11:53) at the time of writing; its next refresh (back-off) must be observed. If it still fails with the same message after a fresh attempt on the settled tree,
  re-run probe3.ts (`bun 🗑️generated/member-b/probe3.ts`) while the failure happens: the first ERR line names the owner and reproduces it in seconds.

## Files changed
None (no code defect found; no source edit made). Hardening idea (not done, would be a design change): make the duplicate-name error list BOTH manifests so a move in flight is diagnosable.
