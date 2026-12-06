# Lane Publication Race ("destination names another source")

## Symptom
Concurrent `repo cargo --store=shared ...` runs failed before compiling with
`workspace package destination names another source: .../repo-5/node_modules/@semio-tech/framework-time-travel-ts`
(`🗑️generated/bridge-7.log`, `world-7.log`). Afterwards the links were correct.

## Root cause
`launcher/📦️workspaces/🔗️publication/🦀️.rs` recorded the source directory identity (dev+inode) once in `Prepared::inspect`
and compared it later in `matched` (inspect and publish) and `recheck` (create). A peer run syncing the same shared lane
(`repo-5`) replaces the source directory (new inode, same path) in between. The link still names the right path, but the
inode comparison saw "another source" (or "owner changed") and the run aborted. Link creation itself was already race-safe
(`symlinkat` + EEXIST -> `matched`).

## Fix
- `matched`: a link that differs by inode is accepted when destination and source canonicalize to the same path (`names_source`); a link to a genuinely different directory is still refused.
- `recheck`: owner change is now `ErrorKind::ResourceBusy`; `publish` re-observes the source identity (within-root check, directory check) and retries up to 8 times (`REOBSERVATIONS`).
- Fixtures: language-agnostic case table `launcher/📦️workspaces/🧫️fixtures/🔁️.json` (cold/linked, replaced/stable, foreign link).
- Test: `converges_when_peers_replace_the_source_identity_between_inspection_and_publication` replaces the source after inspection and publishes from three concurrent workers per case.

The Go twin (`📦️packages/🐹️go/📦️workspaces/🐹️.go`, `workspaceLinkMatches`) compares fresh `os.Stat` of both sides at call time, so it has no stale-identity window and is unchanged.

## Not changed
No new lease: publication is idempotent and convergent; a lease around lane sync (`repo leases status`) would only serialize what is now safe.
