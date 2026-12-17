# Inline Interaction Reservation — 16 December

The traced `noteShellCommand` held its own command lane after the typed-operation slot census climbed to 64/64. Inline interaction admission reserves an exact typed-operation slot; the former completion path queued paid lease retirement without clearing that reservation. The next reserved shell command could therefore find no vacant slot and return pending on every turn.

The inline route now uses the existing `finish_reserved_emit_producer` owner on both success and failure after admission. That helper clears only the matching reservation and queues the same paid lease retirement. The route documentation now describes the short-lived reservation and lease.

A language-neutral fixture drives 70 hover interactions, checks each exact reservation, admits and settles a following shell note, and checks slot, permit, cancellation and index emptiness before paid close. An independent SQLite slot oracle passed (`20261216T022723253Z-67970-nsxdit`). The managed browser trace is the live red evidence; the real-owner Rust regression has been authored but has not been compiled or run, to avoid a competing native build. Its smallest target, subject to normal repo test discovery, is:

```sh
repo test-rust semio_plugin_tests_14_2::plugin_builder_contract_tests_4::inline_interactions_release_reservations_before_next_shell_note
```

The candidate browser replay has not yet been run against the changed component. Early errors after the acquired permit now flow through the same release owner; error-path fault injection remains unverified.
