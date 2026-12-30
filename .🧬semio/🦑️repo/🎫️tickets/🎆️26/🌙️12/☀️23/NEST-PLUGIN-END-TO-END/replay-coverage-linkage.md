# Replay coverage linkage

`repo test-file` on the app-channel package entry reproduced the release failure: missing `🧮️replay-coverage/client.ts`. The app-channel facade and both renderer adapters call this client, so removing its consumer would remove live behavior. The command and frame codecs also import nonexistent `📜️replay-coverage-wire/🟦️.ts`. The Rust channel archive declares nonexistent `📜️replay-coverage-wire/🦀️.rs`, while channel and reactor code refer to that protocol.

The current tree has command/reply shape declarations but no authoritative complete wire codec, client, or matching Rust wire implementation at the declared paths. The 482 files changing during source snapshot capture and the unavailable or incomplete agent claim/inbox ledger leave concurrent ownership unresolved. The missing replay coverage protocol was not fabricated; inventing coverage results or partial wire semantics would compromise the witness. The earlier archive-ingress validation callback had been lost from command-codec during concurrent edits and was reapplied without touching the new replay branch.

Complete and atomically land the actual replay-coverage wire schema and Rust/TypeScript codecs and client, verify the command-ingress callback, then rerun the package entry and archive-ingress regression followed by the descriptor build. The package-entry test is red on snapshot 464c26f and no green result is claimed.

## Follow-up verification

The Rust and TypeScript wire modules, retained driver, client and envelope exports arrived in the shared tree while this task was in progress; they were not overwritten. The package-entry and protobuf-oracle archive-ingress tests passed on snapshot `0f5b93f`. A new client test was initially red because its input was not a valid backbone frame; after encoding a canonical mutations envelope it passed on snapshot `c5052d4`, checking the acknowledged result, operation sequence and preservation of caller bytes. No native release result is claimed by this check.
