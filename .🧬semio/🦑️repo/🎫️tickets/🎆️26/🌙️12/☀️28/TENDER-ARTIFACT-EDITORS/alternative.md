# GAEB X85 alternative bids

Choose **Export**, **Create bid**, then **GAEB X85**. Enter the bidder address and submission date. Confirm any zero-priced positions explicitly. Review the proposed work, VAT rates and totals before downloading the XML, PDF, Layout or project ZIP. The bidder and date belong to the offer. The bill's client and date stay distinct. The X85 schema omits the client address, so the client name depends on Tender metadata.

Open the proposal and select **Compare with current bill**. The comparison matches unique row codes, reports additions, removals and changed fields, and shows a gross difference only for comparable priced bills in the same currency. Matching codes alone do not prove equivalent work. Confirm the descriptions, units and quantities. X85 does not enter the X84 ranking or apply prices to an existing request.

The import preview offers bidder edits for reproducible originals. To change the proposed scope, keep the original in History and open the proposal as a separate project. Edit the grid, then select **Prepare X85 with current bill** from History. Ordinary estimate exports contain the bill alone. PDF, Layout and ZIP from the X85 preview retain the XML, which contains prices and personal contact information.

## Evidence

- [Scope and exclusions](alt-wire.md) and [initial review](alt-audit.md). The published [GAEB DA XML 3.4 schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip) provides DA85 and its library. Native and browser XML matched byte for byte for single-rate and mixed-rate fixtures. The standalone GAEB Rust tests passed all 26 cases.
- [Browser journey](verify-alt-browser.mjs) ran against the staged files offline in English and German. It covered opening all four outputs, comparisons, bidder and country revisions, saving the original, reloading, downloading the same bytes and reusing the bidder details. [Independent verification](verify-alt-files.mjs) used libxml2, PDF.js and fflate to check conformance, visible text and exact XML recovery in both languages.
- [Native profile checks](verify-native-profiles.py) found twelve editor profiles and validated edited X80, X81, X82, X83, X85, X86 and X87 files. All 38 Hub tests passed with the updated descriptor, including native preview, command serialization, downloads and phase-specific saves. [Revised native XML](verify-alt-revision.mjs) passed through both browser publication formats in both languages with the adjusted price and original XML intact.
- Strict TypeScript, 680 tests, five development variant checks and the Chrome suite passed. All fifteen staged assets matched two clean builds. Offline subpath launch passed for all four artifact editors. The X86-to-X87 workflow passed again in both languages.

## Boundaries

This workflow covers independent, fully priced alternative bills using New or omitted status. Tender rejects Modified, Identical and N/A records at this boundary. Use the [referenced X83 workflow](reference.md) for those records. Attachments are excluded from newly generated alternatives. Keep original vendor documents for fields outside the model. The current native component was tested through the Hub Rust suite. Earlier WebAssembly guest tests predate X85 and X87. A mounted desktop session and vendor certification remain outstanding.
