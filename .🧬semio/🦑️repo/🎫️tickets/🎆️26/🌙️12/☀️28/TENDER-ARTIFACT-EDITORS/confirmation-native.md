# Native GAEB X87 confirmations

The standalone Rust GAEB library exposes `decode_x87`, `read_confirmation`, `encode_confirmation` and `encode_confirmation_revision`. The exact reader checks the DA87 3.4 namespace and declared phase. The writer emits phase 87 with the existing contract and party fields, verified positions and VAT allocations. The workflow uses the same `GaebOrder` contract data as X86. It selects the phase through the Rust entry point. The browser selects the phase through its confirmation marker.

The priced profile covers ordinary positions, category and bill totals, uniform VAT rates and mixed VAT allocations. It shares the X86 commercial checks, including validation of stated amounts against quantities, prices and tax rates. Companion restoration reproduces the source using its own phase before applying private project or position details. Revisions preserve the contract header and file date. An unchanged bill returns the original bytes. An edited bill requires byte-for-byte reproduction of the original. This protects foreign fields and layout when the native model cannot represent them.

All 23 Rust library tests passed. The added test covers phase and namespace mismatches, contradictory totals, uniform and mixed VAT, and preservation of the original confirmation and its metadata. It also checks that the revision preserves phase 87 and refuses a changed bill when the source includes foreign content. The repository test command stalled. Verification ran with the pinned standalone nightly, the repository dependency cache and an isolated Cargo target under the ticket.

The independent XML parser confirmed the namespace, phase, file date and expected mixed VAT allocations from the shared order fixture. Native and browser files matched byte for byte for mixed VAT, uniform VAT and a private companion with Unicode and nontrivial numeric values. The browser reopened the three native files as editable confirmations with the original metadata. Libxml2 validated all six outputs against the official DA87 3.4 schema.

- [Browser fixture generation and independent XML checks](verify-confirmation-native.mjs)
- [Official GAEB DA XML 3.4 September 2026 schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip)
