# Native CRBX revisions after external price edits

The Rust codec previously accepted descriptive edits after reconciling external G6 revisions and regenerated the whole E1S member. This changed bidder price status `A` to `F`, removed the UTF-8 BOM, standardized line endings and removed record padding.

The revision now keeps the source framing and reuses an externally edited amount record where its wire address still belongs to the same native position. It updates the affected fixed-width fields, refreshes the native companion and rebinds any position attachments. Unrelated archive members continue to be copied through with their source data.

The regression uses the shared `sia-reimport.json` and `sia-preservation.json` scenarios. It imports external quantities and bidder prices, verifies a byte-identical no-op, revises project and position text and unit, changes the bidder price again, and checks the auxiliary archive member. The original implementation failed the BOM assertion. The pinned Rust nightly passed all 16 SIA codec tests with a locked manifest and isolated build output. Python's ZIP library independently checked member CRCs and the fixture's E1S columns, trailer count, companion identity and attachment content.

The repository fleet did not produce a test result during the run, so the recorded pass comes from the isolated native Cargo run.

Rust decoded the browser's regenerated CRBX packages in both companion placements and verified exact native identities, text, units and bidder amounts. Native no-op re-export returned each browser package byte-for-byte. Chromium imported the Rust-generated package and also preserved it byte-for-byte on no-op. [Independent archive verification script](./check-swiss-native.py)

For reproduction, create the ticket's `🗑️generated/swiss-native` directory and set `TENDER_SIA_FIXTURES` to its absolute path for the native SIA test run. Pass the resulting `descriptive-revision.crbx` and the plugin's `🧪️tests` folder, in that order, to `check-swiss-native.py`. The [worker control](swiss-wire.md) uses the same output path for the reverse import.
