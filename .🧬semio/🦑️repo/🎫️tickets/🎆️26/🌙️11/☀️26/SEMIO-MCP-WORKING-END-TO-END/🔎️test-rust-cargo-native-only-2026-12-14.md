# test-rust: command.cargo-native-only

Cause: `runRepoV1` of `🦀️test-rust/⌨️command/🟦️.ts` spawned `readyRepoBinaryV1(homedir())`, whose first candidate is the 444 KB portable bootstrap launcher `~/.local/share/semio/launcher/bin/repo`. That launcher serves every command through the TypeScript door (`build:implementation-source`), which refuses `cargo` with `command.cargo-native-only`. Evidence: task logs show `build:implementation-source` followed by "Cargo runs only through the native repo binary" for the nested call.

Fix: `testRustProgramV1` = `SEMIO_REPO_BINARY` if set, else `healthNativeEntryV1` (`~/.local/bin/repo`, the native binary), else `repo`; the child gets `SEMIO_REPO_BINARY` set to it plus the clean `nativeCargoEnvironmentV1`.

Test: `🦀️test-rust/🧪️tests/🟦️.ts` last test (fake spawn port) pins the executable and the environment.
Not verified live end to end (host memory capacity wait); promoted green.
