# Native GAEB X86 orders

In a Tender editor, choose **Download GAEB X86 order** or **GAEB-X86-Auftrag herunterladen**. Enter the order number, order date, file date and both addresses. The client's name must agree with the bill. Tender reads the generated file back and compares both the bill and the contract fields before offering the download.

Open an existing order with `s.tender.gaeb@1/x86#editor`. Preview shows the order number, date, parties and addresses above the bill in English or German. Save preserves the original bytes when the bill is unchanged. For edits, the native encoder first checks that it can reproduce the original file exactly. Unsupported changes stop the save. Use the [browser order editor](order-release.md) for supported changes to individual contract fields in external XML. Downloading a new order only uses the current bill and the details entered in the form. It does not carry forward additional clauses.

The shared editor accepts a native file and a bill projection of up to 128 KiB each. A new bill has no implicit contract. The generic GAEB selector still opens X82. X86 has its own native profile and the standalone website uses its dedicated order form. Desktop OS file association and automatic discovery outside the Tender plugin were not exercised.

## Evidence on macOS

- The locked Hub component passed 33 tests with both generated descriptors installed. The [independent profile checks](verify-native-profiles.py) verified all ten editors, including opening, saving and the new command arguments. Libxml2 validated the edited X80, X81, X82, X83 and X86 files against the publisher's 2026-09 schemas. All three [desktop picker tests](native-picker.rs) passed with the real declaration resolver.
- [Browser and Rust interoperability](cross-x86.md) covers single and mixed VAT, revised descriptions and prices, noncanonical input, unsupported clauses and unchanged source bytes.
- [Offline mobile check](verify-order-offline.mjs) with the staged Pages directory and `--native` opened four native files in Chrome using German at 390 × 844. It changed the contractor's city to München, downloaded each result and checked the new address. All four outputs passed DA86 schema validation.
- The [development catalog renderer](render-native-profile-catalog.ts) reported no changed or obsolete entries and 74 diagnostics. The refreshed receipt and catalog passed both freshness checks. The browser suite passed all 607 tests and an independent static build matched all 15 staged files.
- The shared tooling stalled on capacity and the installed MCP server rejected its command inventory. Verification used the workspace Cargo toolchain, Node, Python and libxml2 directly. A ticket-local build of the repo command restored MCP access. The installed command was unchanged.

These checks cover the tested exchange profiles. They do not establish conformance for all vendor extensions or a production guarantee.
