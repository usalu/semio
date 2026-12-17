# test-rust refused with `command.cargo-native-only`: fix (2026-12-14)

## Symptom
`repo test-rust -- <crate>::<module>::<test>` (and `mcp__repo__test_rust`) waited for capacity, then failed with
`Cargo runs only through the native repo binary` (refusal `command.cargo-native-only`) and every part was judged `split`.
`repo cargo --store=shared --configuration=prototype -- test ...` typed in a shell worked.

## Root cause
The TypeScript test-rust command spawns its Cargo child with `runRepoV1`, which picks the program with
`readyRepoBinaryV1(home, env)` (`🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`). That function returns the first of
`~/.local/share/semio/launcher/bin/repo` and `~/.local/bin/repo` whose `--version` is "current", and "current" was a
version comparison only (`launcherVerdictV1`: >= `minimumLauncher` 1.1.0).

On this machine the first directory holds the 428 KB bootstrap seed launcher (`repo launcher 1.1.0 (contract 1), seed, runtime ...`),
which reports the same version as the native repo (69 MB, `~/.local/bin/repo`, dispatching to `~/.local/share/semio/repo/g/<hash>/repo`).
The seed only starts the TypeScript front door, it has no native Cargo ingress. So `repo cargo ...` spawned through it went
`door` -> `runOwnedBuildInLeasesV1` -> `command === "cargo"` -> `refuseBuildV1("invalid", "command.cargo-native-only")`
(`⌨️command/⚙️runtime/🟦️.ts`), after the capacity wait of the door. The shell `repo` resolves `~/.local/bin/repo` first (native), hence the manual success.
The doc comment of `currentLauncherBinaryV1` already promised "a bootstrap seed never qualifies"; only a seed without a version was rejected.

Verified: `~/.local/share/semio/launcher/bin/repo --version` prints `..., seed, runtime ...` and `repo cargo ...` through it prints
`Capturing a consistent source snapshot for repo cargo ...` (the TS door); the native binary prints `[tools] cargo waits for machine capacity.`.
The test-rust environment itself (dumped at spawn) carries nothing that makes the native ingress decline; only the program differed.

## Fix
- `🚀️launcher/🔖️current/🔣️.json`: new `seedPatterns` (en and de first line of the seed).
- `🚀️launcher/🔖️current/🟦️.ts`: new `launcherIsSeedV1(output)`.
- `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`: `currentLauncherBinaryV1` requires `current && !seed`, so `readyRepoBinaryV1` skips the seed
  (all callers benefit: test-rust, test-file, offload worker, fleet collect, needs).
- Tests: `🚀️launcher/🧪️tests/🔖️current-launcher/🟦️.ts` (seed vs native version line, en+de) and
  `🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` (current seed in the launcher directory loses to native in the tool directory; German seed line; seeds alone yield no binary).

## Rebuild / install
None: TypeScript only, the native binary is unchanged. The sealed implementation is promoted automatically from the live tree
(or force with `SEMIO_REPO_SEAL=promote repo test-rust x::y::z`). Optionally `repo run repo-mcp:install` refreshes the installed native binary; not required.
Machine note: the seed at `~/.local/share/semio/launcher/bin/repo` is what `/usr/local/bin/repo` links to; that is fine, it is the launcher, it just no longer serves as the spawn target.

## Results
- `repo test-file` launcher test: 5 pass. Ready suite: the suite needs the pinned bazel (not provisioned here: `repo tools setup all`); the touched test passes with `bun test -t` (14 expects).
