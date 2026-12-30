# Committed selection receipt: Rust reference tests

Ticket-only reference inputs: `native-name-receipt.rs`, `native-name-receipt-tests.rs`, `native-name-receipt-forge.rs` and `native-name-receipt-move.rs`. The selected-publication independent schema/oracle and 14 neutral cases are in `native-name-publication-splice.schema.json`, `native-name-publication-splice-cases.json` and `native-name-publication-splice.test.ts` (earlier independently validated, see `native-name-publication-splice.md`). This new Rust reference has not been compiled or run.

The host has private receipt construction, a non-Clone moved receipt, and a consuming transfer checked against host identity, full 32-byte revision, native instance, document, mount, selected entity and a checked selection generation. Separate external crate fixtures attempt private construction and use-after-move; expected compiler errors are E0451 and E0382 respectively. Positive tests cover exactly one transfer, same-selection change-away-and-back, retirement, full revision suffix, foreign mount and identical-looking foreign host. Private test-only constructors simulate the authoritative source: the reference does not introduce a production owner or a public issuance API.

The actual run `20261228T144531098Z-16231-vmcg9w` was capacity queued for a 3,584 MB Rust reservation and cancelled while still queued (exit 130). No red or green compiler result exists. No admission boundary was bypassed. The test inputs were written before the implementation, but test-first execution remains pending. Earlier neutral results do not prove this Rust source compiles.

When capacity allows, run the following from the repository root through the ordinary repo boundary. The first command builds the tests, the second executes them, then build the library and compile each external negative independently. The negatives must fail specifically with the cited diagnostic; unrelated errors do not pass. All output belongs under the ticket generated folder. Use an admitted repo runner for the produced test executable; do not run it directly outside the repo boundary.

```sh
T='./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE'
repo tools exec --light rustc -- --test "$T/native-name-receipt.rs" -o "$T/🗑️generated/native-name-receipt-test"
repo capacity run --memory=256 -- "$T/🗑️generated/native-name-receipt-test"
repo tools exec --light rustc -- --crate-name selected_receipt --crate-type lib "$T/native-name-receipt.rs" -o "$T/🗑️generated/libselected_receipt.rlib"
repo tools exec --light rustc -- "$T/native-name-receipt-forge.rs" --extern "selected_receipt=$T/🗑️generated/libselected_receipt.rlib" -o "$T/🗑️generated/native-name-receipt-forge"
repo tools exec --light rustc -- "$T/native-name-receipt-move.rs" --extern "selected_receipt=$T/🗑️generated/libselected_receipt.rlib" -o "$T/🗑️generated/native-name-receipt-move"
```

This compact contract intentionally does not model bounded window/locale/Name bytes, string allocation, authoritative committed-render creation, real identity issuance, checked exhaustion handling, a mounted private host slot, async cancellation, funded retention or paid close. It cannot prove the actual host binds the source and lifecycle or that final Name dispatch is safe; those need the framework splice and real original-owner tests in `native-name-splice-mapping.md`. Numeric host/document/mount identifiers here are simulation values only, not a suggested production capability. No shared source or published UI was changed.
