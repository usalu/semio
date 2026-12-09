# repo cargo refused with command.cargo-native-only

## What was wrong

- The sealed TS build implementation (promoted 05:59) throws `command.cargo-native-only` for `cargo` in `⌨️command/⚙️runtime/🟦️.ts:53`. `cargo` is now a native Rust verb (`⌨️command/🦀️cargo/🦀️.rs`, linked into `⌨️cli/🧭️repo-cli/🦀️.rs`).
- The installed `~/.local/bin/repo` was `versions/neutral-112537/repo` (Dec 6, 9.6 MB): an old Go launcher with no native command tree and no `, seed, runtime ` marker. It forwarded `cargo` to the TS kernel, which now refuses it.
- The bootstrap was blocked by two things:
  1. `repo run repo-mcp:install` still works through the TS path, and its release build succeeds. The native installer then refuses with "Native installation refuses an executable owned by another installer" (`💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`, `legacy_dispatch`). The public entry was a symlink whose target is neither the verified bootstrap link nor a physical launcher seed (the Go launcher has no seed marker and is above `maximumBytes`).
  2. Other agents' in-flight edits broke two of my install runs: a missing `📋️status/🦀️.rs` module in `🚢️fleet-status/📥️readers/🌊️backlog` (landed minutes later) and a `__tr(...)` trace write to a deleted `🗑️generated/trace.log` in the `GET-PROCEDURAL-3D-WORKING-END-TO-END` ticket (I recreated that empty directory, nothing else).

## What I did (documented zero-touch path, no seal override)

1. Ran the launcher seed installer into the public directory: `bash 🚀️launcher/📥️install/🐚️.sh ~/.local/bin`. It accepts a link inside its destination and published a physical Rust seed at `~/.local/bin/repo` (launcher 1.1.0, contract 1).
2. Ran `repo run repo-mcp:install`. The native installer takes over a physical launcher seed, so it published the native generation. `~/.local/bin/repo` is now the 220 MB native binary and `repo --version` answers.
3. `repo cargo --store=shared --configuration=prototype -- ...` now runs through the native verb (no `command.cargo-native-only`).
4. `SEMIO_REPO_SEAL=promote` was not used and no running build was touched.

Remaining gap, not fixed: `repo_bootstrap` in `🔩️native/🥾️bootstrap/🐚️.sh` builds its seed in a temp directory, so a stale unmarked launcher at the public entry still makes the native installer refuse. Running the seed installer into `~/.local/bin` first, as above, is the recovery. The old copies `~/.local/bin/versions/{9feb4b48048910db,neutral-112537}` are now unreferenced and can be deleted.

## Lock<T> review (`🫴️retained/🦀️.rs`)

- Sound: `Sync` for `Lock<T: Send>`; `Acquire` on the successful CAS and `Release` on guard drop; guard drop always releases (also on unwind, no poisoning).
- Fixed: `LockGuard` was auto-`Sync` whenever `T: Send`, so `&LockGuard<Cell<_>>` could hand out `&T` on two threads. Added `unsafe impl<T: Send> Send` and `unsafe impl<T: Sync> Sync` for the guard, as `MutexGuard`.
- Fixed: `lock()` retried a CAS plus `yield_now` forever. It now does a load-only wait (no cache-line writes), 64 `spin_loop` rounds, then `yield_now` between loads.

## Verification

Not complete: the actor-host lib run (`repo capacity run --memory=3072 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path <actor-host> --lib -j 2`) now reaches the native cargo verb and capacity admission, then stops in the manifest closure: "A Cargo path dependency has no manifest: .../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📦️packages/🦀️rust/Cargo.toml". Another agent is deleting the `✏️s/🔌️plugins/*` trees (about 74k worktree deletions, still changing at 08:27, the stdio artifact moves to `🎛️commands/🗄️stdio`), while the other plugin `Cargo.toml` files still point at the old stdio path. Earlier the root `package.json` was missing for about 8 minutes (transient). Rerun the command above once that move lands. Lock<T> changes were not compiled yet; 38/38 is unconfirmed.
