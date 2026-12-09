# Launcher seed route fix

Root cause: the Rust seed (`launcher/📥️install/🦀️.rs`, built by `📥️install/🟨️.mjs`) had no route planner. Every argument vector went to the build door entry, so `dev mcp stdio os`, `mcp` and `--version` hit the build door's "Unknown command". The older 6.5 MB launchers were the Go launcher, which plans routes; the seed install of 2026-12-06 12:41 replaced them.

Fix: the seed now plans `workspace` (`dev mcp stdio os ...` -> `📜️script.ts`), `mcp` (refusal with `repo run repo-mcp:install`, exit 2), `version` (`--version`, `-V`, answered by the seed), else `build`. The installer validates and passes the registered workspace entry (`SEMIO_SEED_WORKSPACE`). Shared vectors: `routes` in `📥️install/🧪️tests/🔣️.json`, checked by compiling the seed and calling `--semio-seed-route`.

Files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/{🦀️.rs,🟨️.mjs,🧪️tests/🟦️.ts,🧪️tests/🔣️.json}`.

Tests: `bun test` of the install tests: 4 pass (`repo test-file` is currently refused by an unrelated Vitest capture error). Reinstalled with the installer; `repo --version` prints the seed text, `repo mcp` prints the install refusal, `repo dev mcp stdio os --help` prints the dev help.

Limit: routes not listed in the README table other than the above still go to the build door (the seed has no catalogue), so e.g. workspace-only verbs like `examples` still report Unknown command there.
