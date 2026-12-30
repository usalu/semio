# Native CRBX position attachments

Rust CRBX revisions verify the position attachment manifest against the Semio companion, the original E1S member, and the linked files before returning or publishing a revision. The manifest requires an exact attachment path and a stable item ID paired with a unique, nonempty position code. Numeric edits produce an updated E1S digest. The retained ZIP member records and linked attachment bytes remain byte-identical. Ambiguous archive paths, missing or modified files, oversized metadata, changed position identities and a stale E1S digest all cause revision refusal.

Native CRBX decoding also reconciles verified companions when external changes are confined to IfA18 G6 amount columns. It uses the same reserve position assignment as the E1S encoder to recover the original item IDs, codes and commercial terms. The attachment manifest still independently requires an exact E1S digest.

All 16 native SIA unit tests passed. The cross-runtime test uses a shared JSON fixture with a custom reserve position and a binary attachment. The browser created the original CRBX, Rust revised it, and the browser opened the resulting attachment list and published a second revision. The independent fflate ZIP reader and Node SHA-256 implementation verified the linked bytes and both manifests. The cross-runtime test also verified the retained raw local ZIP record and central-directory entry, excluding its relocated offset.

The repository launcher could not acquire the required compiler partition. Verification used the installed Rust nightly with separate target and build directories inside the ticket.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
check="$PWD/$ticket/🗑️generated/native-links"
manifest='✏️s/🔌️plugins/📑️tender/🗿️artifacts/sia/📦️packages/🦀️rust/Cargo.toml'
mkdir -p "$check"
node "$ticket/verify-native-position-links.mjs" prepare "$check"
CARGO_HOME="$HOME/.cargo" CARGO_TARGET_DIR="$check/t" CARGO_BUILD_BUILD_DIR="$check/b" \
  RUSTC_WRAPPER="" RUSTC_WORKSPACE_WRAPPER="" RUSTC="$(rustup which rustc --toolchain nightly-2026-07-20)" \
  SIA_POSITION_ATTACHMENT_OUTPUT="$check" cargo +nightly-2026-07-20 test --locked --manifest-path "$manifest" --lib
node "$ticket/verify-native-position-links.mjs" verify "$check"
```
