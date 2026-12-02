# Durable Group Cut7 Constructor Fields

Cut7 compilation reported E0560 for `invalid_receipt_retirement`, `journal_receipt_invalid`, and `invalid_receipt_turn_started` in the two fixed-three commit constructors. The live declaration has since regained all three fields: an `Option<InvalidJournalReceiptRetirementV1>` and two `bool`s. Both live constructors initialize them to `None`, `false`, and `false`; the live journal commit and retirement paths actively use them. Removing these initializers would therefore be incorrect for the live type.

A ticket-local static field inventory checked that both constructor field sets exactly match all 32 fields of the live struct, with the three types and defaults above. It passed. This is a source consistency check, not a Rust compilation; no product file was edited and no build was started in this investigation. The next captured build must establish compiler success for its own snapshot.
