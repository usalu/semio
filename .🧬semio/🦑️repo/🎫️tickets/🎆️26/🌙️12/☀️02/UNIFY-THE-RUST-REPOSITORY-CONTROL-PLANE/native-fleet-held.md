# Native Fleet Held Board

`repo fleet broken held [--json]` reads the existing held-change board in Rust. It selects the store from the journal's machine record and environment policy, admits it through the bounded fleet store gate, then validates each record with the shared Held schema. The command keeps records within the declared expiry window, orders text diagnostics by recency, and renders the existing English and German messages. Store reads have a deadline even after the initial probe answers.

The public hostname command only offers interactive `apply`. The current owner retains that command and its confirmation. Broken sweep and dependents also retain their current owners.

## Verification

- Against an isolated fleet store, the native CLI and full TypeScript launcher produced identical German text and equivalent JSON for fresh, expired and invalid records. Both returned exit 0. Both reported a missing store with the same text and exit 1.
- The shared neutral fixture covers the inclusive expiry boundary, exclusion of invalid records and selection of the first new compiler diagnostic. The TypeScript fixture and independent SQLite projection agreed.
- The fleet board proof used its own store directory. No hostname change, sweep, service start, or service stop was issued.
