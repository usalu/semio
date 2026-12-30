# Uniform VAT in native SIA exchange

The Rust E1S writer derives the rate from every item, including zero-price and zero-quantity positions. If there are no items it uses the project rate. A shared item rate is written as the document-wide C203 condition. A zero rate is represented by the absence of that condition. Mixed item rates fail before packaging. The original project rate and explicit item overrides survive CRBX through the exact companion.

A canonical CRBX, including a companion-free canonical source, can be regenerated with a deliberate change to the shared rate. Revisions that retain externally edited E1S records require the effective VAT rate to stay the same.

The language-neutral `sia-vat.json` fixture covers uniform explicit 2.6%, explicit zero, an inherited and explicit 8.1%, and mixed rates. The new Rust test failed against the original writer, then passed with the implementation. A second regression assertion failed against the original external-edit revision behavior, then passed with the VAT guard.

All 17 native SIA tests passed with the pinned Rust toolchain. Chromium reopened the native CRBX exports and revisions and produced byte-identical E1S for the supported cases. Native Rust reopened the Chromium-issued CRBX files with exact model equality. The independent fflate ZIP reader and integer arithmetic in `verify-sia-vat-native.mjs` checked the embedded E1S bytes, C203 conditions and gross totals of 20012, 19505 and 21085 cents.
