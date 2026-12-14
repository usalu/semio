# test-rust: why `repo cargo` reached the TypeScript door (2026-12-13)

## Root cause (live code, not the snapshot)
`readyRepoBinaryV1` (`🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`) lists `~/.local/share/semio/launcher/bin/repo` before `~/.local/bin/repo`, and accepts the first one `currentLauncherBinaryV1` calls current. That check used only `launcherVerdictV1(...).current` (version >= 1.1.0) and ignored `.seed`.

On this machine the launcher directory holds the 444 KB portable bootstrap seed. It prints `repo launcher 1.1.0 (contract 1), seed, runtime ...`, so it counted as current, won the lookup, and was spawned as `repo cargo ...`. The seed serves every command through the TypeScript door, which refuses `cargo` with `command.cargo-native-only` ("Cargo runs only through the native repo binary"). That matches the log: the child printed "Capturing a consistent source snapshot for repo cargo ..." and then ran the door script.

The 64 MB native `~/.local/bin/repo` reports `repo launcher 1.1.0 (contract 1)` without `seed`. It was never selected.

`nativeCargoEnvironmentV1` is fine: it strips the private caller variables and pins the contract. PATH is also not the cause, since `~/.local/bin` comes first and the fallback `"repo"` was never used.

The existing test used a stale seed format (`repo launcher seed (contract 1)`, no version), so it never exercised the real seed output. The sealed snapshot's copy is not the cause. The bug is also in the live code.

## Fix
- `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`: `currentLauncherBinaryV1` now treats a launcher as current only when `verdict.current && !verdict.seed`.
- `🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts`: the seed rows now use the real seed output (`repo launcher 1.1.0 (contract 1), seed, runtime /x, root /y`), so the test fails without the fix.
- Backups: `.../SEMIO-MCP-WORKING-END-TO-END/🗑️generated/flight67-backup/test-rust-route/{ready.ts,ready.tests.ts}`.

## Tests
- The focused ready test ("a native stage that ends 0 ...") passes.
- The full ready and test-rust suites were started in the background. See the reply for their results.

## Promotion
Needed. The `repo` command runs the sealed snapshot of the build tool, so the fix reaches `repo test-rust` only after `SEMIO_REPO_SEAL=promote` (or a landing). I did not promote it or run the test-rust command.

Workaround until then: set `SEMIO_REPO_BINARY=~/.local/bin/repo`. The test-rust command still passes `readyRepoBinaryV1` first, so this only helps callers that read the variable directly, such as `runNativeCargoWordsV1`.
