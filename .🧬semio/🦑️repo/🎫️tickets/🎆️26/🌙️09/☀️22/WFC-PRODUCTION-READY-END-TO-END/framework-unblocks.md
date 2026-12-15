# 🧱️ Framework Unblocks

Minimal edits to shared framework code that blocked every WFC build.

## 2026-12-14 21:55: Store Codec Pair Re-Exports

- **File:** `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs:166`
- **Break:** an edit from about 21:12 added `OriginalOwnedPairJob`, `OriginalPairIdentity`, `OriginalPairStage` and `OriginalTypedPairStage` to `pub use pair::{...}`.
  - `📜️pair/🦀️.rs` never declares `mod job`.
  - `OriginalPairIdentity` is defined nowhere.
  - `semio-os-store-codec-registry` failed with E0432 for more than 40 minutes, blocking all workspace builds.
- **Change:** removed only those four names from the re-export.
- **Untouched:** the `🧩️job` module and the layout plugin's `🔎️original-body` users remain as they were.
- **To re-add the names**, whoever owns the in-flight pair-job work must:
  - declare `#[path="🧩️job/🦀️.rs"] mod job;` in `📜️pair/🦀️.rs`;
  - define `OriginalPairIdentity`.

## 2026-12-15 04:45 · instance-commands arity

- **Problem:** `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` passed a stale `false` to `dispatch_typed_command_inner`.
- **Cause:** the definition in `📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs` dropped that parameter at 00:22. The callers were last touched at 21:12.
- **Fix:** I removed the argument at both call sites.
- **Why:** it unblocked the wfc2d, wfc3d and bitmap builds.

## 2026-12-15 14:40 · Follow-up after the replica drain

- **Store re-export:** my `🫴️receiving` re-export edit has been replaced by the fleet head version. It is correct now, because `📜️pair/🧩️job` defines `OriginalPairIdentity` and the related names, so nothing is left to do.
- **Replica queue:** about 750 files incoming, down from 435k.
