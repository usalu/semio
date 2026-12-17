# Repo Install Consistency Fix (2026-12-14)

Goal: `repo run repo-mcp:install` succeeds so the installed repo matches the checkout.
Cause: files rolled back to older versions than HEAD (mtime Dec 8-12) while their callers were current. Each fix restored the stale callee from `git show HEAD:<path>`. The old copies were saved to scratch and deleted.

Paths below are relative to `🧰️framework/`.

| File | Mismatch | Fix |
|---|---|---|
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs` | E0063: `Checked` and `Pulse` initializers lacked `released` (Dec 8 version) | Restored from HEAD (`released:false`) |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/🦀️.rs` | E0425: `policy`, `source_digests`, `upgrade_from_store` not exported (Dec 9 version) | Restored from HEAD (publication re-exports, `policy`, `embedded_digest`) |
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs` | E0599: `admission::Error::Unreachable` missing (Dec 9 version) | Restored from HEAD |
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs` | E0425: `IdleRelease` not re-exported by the ledger crate | Restored from HEAD |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs` | E0433: `limits::boundary` module declaration missing (Dec 8 version) | Restored from HEAD |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🦀️.rs` | E0425: `manifests` missing (Dec 8 version) | Restored from HEAD |

No peer-edited (recent) files needed completing.

Result: install run 9 exited 0. `repo --version` shows launcher 1.1.0, contract 1 (the checkout's `CONTRACT` is 1) and no mismatch warning. A new generation `g/bbdba5e2...` was installed.
Note: `git diff HEAD` lists some existing files as deleted because the index has them staged-deleted. Those files are present on disk and were not touched.
