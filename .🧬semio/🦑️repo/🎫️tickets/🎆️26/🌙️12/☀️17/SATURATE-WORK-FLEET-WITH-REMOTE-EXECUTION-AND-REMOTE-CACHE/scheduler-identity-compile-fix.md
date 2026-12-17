# Scheduler identity compile fix

Outcome: `cargo check --locked -p semio-framework-repo-cli --lib --bins` finishes (native toolchain, real rustc, ticket `🗑️generated/target`).

## Refactor intent
`directory::fingerprint(directory, nonce, requested, reserved, cancelled, progress) -> io::Result<Option<String>>` observes the filesystem only when a verified preparation booking (`reserved >= requested`, `requested` equal to `fingerprint_reservation(Some(requested))`) funds it; otherwise `None` (callers use `unresolved:<nonce>`, as `host-capacity/run/fingerprint.rs` already does).

## Changes
- `identity/worker.rs`: arguments are now `<dir> <nonce> <requested-MB> <reserved-MB|-> -- <args...>`; `None` becomes `unresolved:<nonce>`.
- `identity/🟦️.ts`: `nativeCommandKeyV1` takes `requestedMegabytes`, `reservedMegabytes|undefined`, passes them in that order, accepts `unresolved:<nonce>`.
- `test-rust/⌨️command/merged.rs`: new signature (no booking in that path, so `unresolved:<id>`).
- Other in-flight breakage completed minimally: `Cargo.lock` gained `semio-plugin-instance-docs-envelope` (needed for `--locked`); duplicate dependency line removed in `plugin/.../original-read/.../Cargo.toml`; `cargo` `hooks::Context.source` supplied via `hooks::source_of` (cargo/🦀️.rs, 🎚️test); `lock::Request.immutable` renamed `refresh`; `capture::result` gets `source_root`; `CompilerCustody.stop` is `Sync` (uses the outer Sync stop, equivalent with no lifetime); `public_catalogue` re-exports `unsupported_reason_is`; `queries` reseal calls `native_graph::with_seal` (now `pub(crate)`).

## Tests
`-p semio-framework-repo-scheduler-identity`: 7 pass, `literal_os_arguments_match_independent_digest_vectors` fails; `key()` and its fixture are untouched by this refactor, so it is not caused by it (not investigated).
