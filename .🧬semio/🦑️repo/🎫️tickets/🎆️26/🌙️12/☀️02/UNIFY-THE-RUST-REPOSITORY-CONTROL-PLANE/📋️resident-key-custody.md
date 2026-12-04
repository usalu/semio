# Resident service key custody

Rust, Go and JavaScript read at most 33 bytes from a checked file handle and admit only a regular 32-byte root key. POSIX requires a key and immediate runtime directory owned by the account with no permissions for other users. Native Windows and Go reject reparse points, check the opened key's file identity, and authenticate the named-pipe server's account before the key is opened. JavaScript uses portable file identity and type checks under the account's runtime profile. The JavaScript worktree and graph clients use the shared reader, and service startup uses it when opening an existing key or completing exclusive creation. The read verifies the pathname again after consuming the bounded key.

## Verification

- Rust passed all six resident unit tests, including the shared root-key matrix. The native CLI passed Windows GNU and Linux GNU cross-checks.
- Go's resident tests passed and the Windows AMD64 launcher tests cross-compiled. The fresh companion is the ticket's `🗑️generated/resident-key/repo-build`.
- Bun passed 37 client, authority, silence, and keepalive tests. The worktree server and invocation authority suite passed 156 tests with one Windows-only case skipped on macOS.
- [`verify-resident-key.py`](verify-resident-key.py) exercised all 11 language-neutral key cases in actual Rust and Go CLI processes against real local sockets on macOS. Invalid keys sent no capability. [`verify-resident-identity.mjs`](verify-resident-identity.mjs) reconfirmed real delegation, scope refusal and revocation on both fresh binaries with Bun's resident service.
