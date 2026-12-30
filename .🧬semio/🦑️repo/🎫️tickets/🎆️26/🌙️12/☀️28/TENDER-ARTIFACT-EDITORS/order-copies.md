# GAEB X86 exchange copies

Generate an order preview, then select **Check standard fields**. The comparison reopens the XML without the Tender companion, shows field changes in pages of 25, and checks position quantities, prices, effective VAT and totals. The separate standard download keeps the GAEB contract and party fields. A revised original retains its source encoding. **Download project ZIP** keeps the complete generated or revised order together with the editable bill. Both actions require an enclosed bill. Header-only orders still support their original download.

On opening a portable project, the application shows the X86 order details only when its bill matches the editable document. A historical original can differ from the current bill. In that case the project still opens, without associating the old contract with the new bill. Select **Keep the original in History** for later retrieval. Other bill formats can omit contract data. Retain the package for a complete copy.

## Integrity

Every portable project now includes the SHA-256 digest of the current bill, and binds an original's name and contents whenever present. The old original-only path had no such checks. Four tests failed before implementation, including substituted but well-formed documents in repacked ZIPs. The current schema requires these digests even without selected files. Previous original-only prototypes without them no longer open. The checks detect inconsistent members. They do not authenticate the sender.

## Validation

- [Standard inspection](order-standard.md) and [order packaging](order-package.md) cover the wire checks and independent XML and ZIP readers. Original-only projects also have a pinned original digest and an independent Node digest check.
- [Offline mobile Chrome](verify-order-copies.mjs) exercised four German X86 workflows at 390 × 844. It exported three full orders and their three standard copies. [The independent check](verify-order-copies.py) validated all six with libxml2 against the [GAEB 3.4 September 2026 bill package](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip). Python verified ZIP contents, both fingerprints, retained terms and exact recovery of each full order.
- [The history check](verify-order-history.mjs) covered a different bill with a historical order, exact original download after reload, reopening the order from History, cancellation and another metadata comparison on mobile. [Firefox](verify-order-firefox.mjs) and [system WebKit](verify-order-webkit.mjs) generated the order, downloaded its standard XML, opened the project archive and verified the restored contractor city and order number.
- The full browser harness initially expected English text in a German session and delivered the operating system launch file again on every reload. The corrected harness checks German text and delivers the launch once. The full Chrome suite, strict TypeScript, 614 tests and five development route tests passed. The staged site matched two independent builds byte for byte. All four editors opened from an offline subpath.

These checks ran locally on macOS. Broader third-party acceptance, full desktop integration and production deployment remain unverified.

