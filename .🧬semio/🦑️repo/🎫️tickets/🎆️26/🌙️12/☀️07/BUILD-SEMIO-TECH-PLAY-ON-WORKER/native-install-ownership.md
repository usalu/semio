# Native install ownership of `~/.local/bin/repo`

## Symptom

`repo run repo-mcp:install` compiled the native command and then refused with `Native installation refuses an executable owned by another installer` (`legacy_dispatch`, `💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`).

## Findings

- `~/.local/bin/repo` (411680 bytes, Dec 6 09:18) is a **launcher seed**, not a native command: `--version` prints `repo launcher 1.1.0 (contract 1), seed, runtime …`. It is a newer seed build than `~/.local/share/semio/launcher/bin/repo` (411696 bytes, Dec 6 09:13, older version line `repo launcher seed (contract 1), runtime …`). The byte difference is the seed source (error texts, version line) and the runtime path, not a different installer.
- No code of the repository writes a seed to `~/.local/bin`. The seed installer (`🚀️launcher/📥️install/🟨️.mjs`, reached through `🔩️native/🥾️bootstrap/🐚️.sh launcher [destination]`, `🚀️launcher/📥️install/🐚️.sh` and `🔵️.ps1`) installs to any destination it is given; the bootstrap's own default is `${XDG_DATA_HOME:-~/.local/share}/semio/launcher/bin`. `🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh` only builds there and symlinks `~/.local/bin/repo` to it (and `/usr/local/bin/repo` on macOS). `🔁️replica/🥾️entry/🐚️.sh` only reads the launcher path. `⌨️cli/🚪️entrypoint/🦀️.rs` only resolves the launcher path for handoff. `link_user_tool` in the bootstrap leaves a regular `repo` alone.
- So the regular-file seed at 09:18 came from a manual run of the documented installer with the public entry directory as destination (`launcher ~/.local/bin`), which the seed installer allowed because `replaceableBootstrapExecutableV1` accepted **any** regular file, including a native command (the receipt `installed.json` shows the native command was installed there and later overwritten the same way).
- `legacy_dispatch` knew exactly three owners of a regular file or link: the launcher path as symlink, the frontend digest, the old receipt digest. A seed in any other place was "owned by another installer", so every worker with such a copy was stuck.
- `launcher/bin/repo.stamp` and `launcher/bin/versions/` are leftovers of an older launcher generation. Nothing in the tree writes or reads them any more, so they cannot be an ownership record.

## Contract (schema-first)

`launcherSeed` in `💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json` (`marker` `, seed, runtime `, `maximumBytes` 4 MiB). A launcher seed is a physical native executable of the platform, at most 4 MiB, that contains the marker of its version line, wherever it was installed.

- Seed installer: replaces a missing entry, an entry link into its destination, or a launcher seed. It no longer overwrites a native command or another installer's file (`replaceableBootstrapExecutableV1` uses `launcherSeedV1`).
- Native installer: additionally takes over the public entry when it is a launcher seed (`launcher_seed` in `legacy_dispatch`); everything else is still refused.
- One definition: both read the same schema constant; the launcher tests compile the real seed and assert it carries the marker.

## Changed files

- `💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json` (constant)
- `💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs` (`launcher_seed`, `legacy_dispatch`, test)
- `💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs`, `🟨️.d.mts` (`launcherSeedV1`)
- `🚀️launcher/📥️install/🟨️.mjs` (`replaceableBootstrapExecutableV1`)
- `🚀️launcher/📥️install/🧪️tests/🟦️.ts`, `🔣️.json` (publication rows, compiled-seed marker)
- `🚀️launcher/README.md` (contract, English and German)

## Verification

- Bun test `🚀️launcher/📥️install/🧪️tests/🟦️.ts` via `repo test-file`: 6 pass, 0 fail (new rows: native command and unrelated file are not replaceable, a seed is; the compiled seed carries the schema marker).
- Install: the native build compiled with the new `launcher_seed` published at 07:41 (`~/.local/bin/repo` 214965544 bytes, sha256 2c547748…, identical to `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo`; previously a 411680 byte seed, sha256 97c54fe7…). The only way the old regular file could be accepted was the seed rule (its digest matched neither the frontend nor the receipt). Generation `04b87466…` is active (`~/.local/share/semio/repo/current.json`, `dispatch-native.json`). Nothing was deleted by hand.
- `~/.local/bin/repo --version` prints the native report (`repo launcher 1.1.0 (contract 1)`, `runtime bun 1.4.2: ready`, `implementation 0.1.0`).
- `repo mcp` answers `initialize` with `{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05",…,"serverInfo":{"name":"repo","version":"1.0.0"}…` (without `SEMIO_REPO_MCP_CLIENT`, and with `claude` or `client`). With `SEMIO_REPO_MCP_CLIENT=claude-code` the native command refuses: `mcp: unknown mcp kind "claude-code" (expected client, cursor, copilot, claude, codex, or kiro)`; the accepted profile kinds are those six (`🔌️mcp/🚀️entrypoint/🦀️.rs`, `PROFILE_ENVIRONMENT`), so use `claude`. Not changed here.
- Launcher still works: `~/.local/share/semio/launcher/bin/repo` (unchanged, Dec 6 09:13) reports `repo launcher seed (contract 1)`, its probe prints `1.4.2` and `--help` runs the repository help.
- Rust unit test `dispatch::tests::a_launcher_seed_at_the_public_entry_is_taken_over_wherever_it_was_installed` (and the existing interrupted-upgrade test) was queued with `repo test-rust` behind the play build's memory gate; see the end of this file for its result.
