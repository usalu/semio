# Cache instance mismatch: environment `semio` versus fleet facts `main`

## Single source of truth

The cache instance is a property of the cache server, published as fleet facts in `<store>/v1/fleet/cache.json`. Its default is `remoteCache.defaults.instance = "main"` in `library/build/policy.json`. It is not a property of the group topology and not of a machine profile. The remote-cache client therefore lets the facts win and warns when the environment names another instance.

## Root cause

The committed source was already correct before this task:

- `topology/🔣️.json` names `cache.instance: "main"` for g1 to g5 (commits 757 and 758). The topology reader refuses any group whose `cache.instance` differs from the policy instance.
- `provision/🐚️.sh` and `🔵️.ps1` no longer write any cache pointer. The `env` operation is gone and a test enforces that neither script mentions `SEMIO_REMOTE_CACHE_ENDPOINT`, `_ACCESS` or `_INSTANCE`. README section "Cache tokens and the worker environment" documents this.

The warning comes from stale machine state written by the older provisioning run, which the current script no longer touches:

- `/etc/zshenv` and `/etc/profile` (both dated Nov 11, root-owned) contain `SEMIO_REMOTE_CACHE_ENDPOINT`, `_ACCESS` and `SEMIO_REMOTE_CACHE_INSTANCE=semio` in the `semio fleet` block.
- `~/Library/LaunchAgents/tech.semio.fleet.replica.plist` and `.compact.plist` (Dec 5) carry the same three variables in `EnvironmentVariables`.
- Every `~/Library/Application Support/semio/service-jobs/*.plist` copies the environment of the process that started the job, so they inherit `semio` from the profile. They are not a source and heal themselves once the profile is clean.

Step 5 of the script only rewrites the block through `write_block` with the fleet address variables, so a rerun removes the stale cache pointer from both profile files and regenerates the LaunchAgents without it.

## Changes

- `topology/🟦️.ts` (`factsV1`): removed the `CACHE_INSTANCE` fact. Nothing consumed `FLEET_CACHE_INSTANCE`, and it restated a value that the policy and the facts own.
- `topology/🧪️tests/🟦️.ts`: added an assertion that `factsV1` has no `CACHE_INSTANCE` key.

The existing tests already cover that every committed group names the policy instance (the reader refuses `semio`, in both languages) and that provisioning writes no cache pointer.

## Tests

`repo test-file -- <topology>/🧪️tests/🟦️.ts`: 79 pass, 0 fail.

## Regeneration on this machine (not done)

Provisioning is root-only (`sudo` asks for a password here, and it rewrites `/etc/zshenv`, `/etc/profile` and the LaunchAgents and reloads the replica service). It was not run, to avoid restarting the replica during running work. Run it in a quiet moment from a terminal:

    sudo bash "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" g1 <origin-id> --user ueli --plan

Check the plan, then run it without `--plan`. Afterwards start a new login shell, or the Claude and terminal sessions, so that the environment no longer exports `SEMIO_REMOTE_CACHE_INSTANCE`. Verify with `env | grep REMOTE_CACHE` and `grep REMOTE_CACHE ~/Library/LaunchAgents/tech.semio.fleet.*.plist`.

Minimal alternative without the replica restart: remove the three `SEMIO_REMOTE_CACHE_*` export lines from `/etc/zshenv` and `/etc/profile` with sudo. Then new shells stop exporting `semio` and the service jobs follow on their next start.
