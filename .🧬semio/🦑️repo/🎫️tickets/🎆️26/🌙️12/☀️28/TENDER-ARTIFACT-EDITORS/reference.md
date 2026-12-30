# Referenced GAEB X85 alternatives

In Create bid, choose X85. Select the original unpriced X83 to link a proposal. Preview the changes by status, then save the XML alone for a recipient who already has the invitation. The two-file ZIP, PDF, Layout and project downloads include both source documents. Share those only with recipients who may read the entire invitation.

Opening a dependent X85 prompts for its X83. A mismatched source leaves the picker available for retry. The pair archive instead checks both documents directly. In the review, download either original, compare the offer to the current project or revise a reproducible bid. Retain the original when opening a separate project to reuse the invitation and bidder from history.

The native editor supports read-only review on the unchanged invitation and export against a retained X83. The paired archive and publication controls are browser features. The two implementations compare the original project, bill and award identifiers where supplied. See [position handling](GAEB-X85-REFERENCE-WIRE.md) for the scope checks. Presence of matching identifiers and totals cannot prove which invitation a third party used. The bundled hashes check integrity and provide no sender authentication.

## Checks on macOS

- Strict TypeScript, 687 tests, five route checks and the Chrome suite passed. All 15 Pages assets matched both builds. Offline subpath launch worked for all four editors. Standalone X85 and X86 to X87 publication checks passed again.
- [Chrome at phone width](verify-ref-browser.mjs) ran offline against the sibling Pages directory in English and German. It covered a conflicting short project name followed by a successful retry, reopening all five downloads, status filtering, downloading both originals, comparing, revising bidder details, saving a separate project, reloading and recovering the exact pair through history.
- [Independent checks](verify-ref-files.mjs) used libxml2 against the [GAEB DA XML 3.4 September 2026 schemas](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip), fflate, Node SHA-256 and PDF.js. Both original files survived PDF, Layout and project recovery byte for byte. The browser decoded the native proposal and reproduced it. A mixed-status fixture produced identical browser and Rust XML.
- 28 Rust GAEB tests and 39 Hub component tests passed. The descriptor matched its source and the development catalog reported a fresh receipt, no changes and 74 existing diagnostics. The current WebAssembly guest and mounted desktop session remain unverified.

## Limits

These checks cover the tested exchange profiles. The reader needs explicit status coverage or an omitted category covering its descendants, unambiguous project identity and explicit prices. Unsupported or irreproducible vendor data may require retaining the originals. The two-document package is a Tender format, limited to 32 MiB, and expects the canonical stored ZIP. The published copies can contain confidential invitation data. Real-device, Windows, Linux and devcontainer checks and external vendor certification remain outstanding.
