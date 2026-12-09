# Repo CLI launch_epoch visibility (E0616)

- Error: `field launch_epoch of struct Link is private` (comp-run25.1.log).
- `Link` lives in `🎛️dashboard/🖥️terminal/📡️sessions/🦀️.rs`; sibling fields (`pending`, `stops`, `sent_starts`, ...) are `pub`, only `launch_sequence` and `backoff` are private internals.
- At inspection time `launch_epoch` was already `pub` (a peer fixed it); the daemon `clients` struct has its own `pub launch_epoch`, so no change was needed from this ticket.
- No other usage sites (`sessions/🦀️.rs` lines 160, 486, 800; daemon supervisor/clients) show evident errors.
- Verification: `repo cargo ... check --manifest-path <cli Cargo.toml>`; log in `🗑️generated/launch-epoch-check.log`. See the final result in the chat report.
