# Brief for every agent working on the native `repo cargo` port

Repo: `/Users/ueli/Documents/semio` (one shared worktree replicated live; peers edit concurrently). Read `/Users/ueli/Documents/semio/CLAUDE.md` first and obey it. Highlights:

- NEVER use git write commands (no commit, stash, checkout, reset, restore, clean, rebase, merge, worktree). Never edit `AGENTS.md`.
- Re-read a file right before editing it. Prefer small targeted edits. Own only the files your assignment lists; if you must touch another file, make the smallest edit and re-read first.
- Do NOT open, close or reopen tickets and do not touch goals. Work inside the existing ticket folder `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END` (scripts and reports go directly in it; throwaway logs only under its `🗑️generated/` folder). Do not write research summaries into chat: write markdown into the ticket folder and refer to it.
- Style: Rust, schema-first (JSON schema is the source of truth, TS output is the oracle on language-agnostic vectors), every feature gets at least one language-agnostic test mirrored by a third-party library or the TS oracle, docstrings start with a unique emoji, no comments inside function bodies, concise code, user-visible messages in English and German joined as `English / Deutsch`, no default language, no legacy or compatibility layers, no new runtime external dependencies, cross-platform (macOS, Linux, Windows), paths of at most 256 chars, crate sources under the 262144-byte `maxSourceBytes` gate (do not `include_str!` big schemas; load big fixtures from disk in tests; copy only the policy subset you need into your own schema and add a test that it equals the full schema).
- Tooling: only the `repo` tooling and cargo with this recipe. Never use `repo dashboard`.
  Build: `env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/488466868768/scratchpad/t nice -n 10 cargo build -j2 -p <crate> --bin repo`
  Tests: same env, `cargo test -j2 -p <crate>`. Never pipe cargo into `head` (SIGPIPE kills it); redirect to a log file under `🗑️generated/` and grep it. Other agents share that target dir, so cargo may wait on a file lock; just wait.
- If a peer's edit breaks an unrelated crate, wait a minute and retry. A different agent owns the `Custody(Kind(InvalidData))` capacity-gate flake: leave it alone.
- No emojis in your prose answers. Final answer: concise report with absolute paths of every file you changed or created, what is verified (with the exact commands) and what is not.

## Where things are

- Native crate (mine): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native` (crate `semio-framework-repo-cargo-native`: `🧬️schema`, `⏱️ledger`, `🎰️jobserver`, `🛤️lanes`, `🛰️broker`, `🧪️tests`). Read `cargo-native-gaps.md` in the ticket folder for status.
- Session wiring: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs` and `.../🛤️session/🦀️.rs` (native verb `repo cargo`).
- TS launcher to port: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` plus sibling folders there (`🏭️generated-sources`, `📥️dependencies`, `🧪️testing`, `🧭️package-owner`, `🪪️request`, ...), and `🗂️workspaces/🦀️cargo/🔒️lock`.
- Capacity gate: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity` (Rust gate crates, TS client) and `.../📚️library/🏗️build/🌡️host-capacity`.
- Admission broker TS (oracle): `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`.

## Ownership (no two agents edit the same file)

- Growth agent: `🛤️native/🛰️broker/*`, a new minimal client module in the host-capacity gate crates, `🛤️native/🧬️schema` keys prefixed `growth`/`fleet`.
- Test-policy agent: new module `🛤️native/🧪️policy/` (name it `🎚️test-policy`), its schema keys prefixed `testPolicy`, and the argument handling in `⌨️command/🦀️cargo/🦀️.rs` for `repo cargo test`.
- Launcher-capture agent: new modules `🛤️native/📸️capture`, `🛤️native/🧾️receipts`, schema keys prefixed `capture`/`receipt`, and `⌨️command/🦀️cargo/🛤️session/🦀️.rs`.
- Launcher-lanes agent: new modules `🛤️native/🌱️seeded-lane`, `🛤️native/🖼️image-shards`, `🛤️native/🏭️generated-sources`, `🛤️native/🔒️lock`, schema keys prefixed `seed`/`shards`/`generated`/`lock`, and additions to `🛤️native/🛤️lanes/🦀️.rs` (retention receipts).
- To avoid schema file collisions: each agent keeps its own schema file `🛤️native/🧬️schema/<topic>.json` (new file) rather than editing `🔣️.json`, and registers its module in `🛤️native/🦀️.rs` with a single `mod` line (re-read before editing). Add new dependencies to `🛤️native/📦️packages/🦀️rust/Cargo.toml` with one-line edits.
