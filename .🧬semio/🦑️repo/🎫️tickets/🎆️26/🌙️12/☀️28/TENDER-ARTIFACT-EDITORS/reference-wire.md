# GAEB description reference exchange

The GAEB DA XML 3.4 X83 schema allows an item to carry either `RefRNo` or `RefPerfNo`, with a required XML `IDRef` on either element. The reference follows the optional `RefDescr` marker and precedes quantity. `PerfDescr` can appear in the item list and has a required `PerfNo` and an optional `PerfLbl` before its description. [GAEB DA XML 3.4 publisher schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip)

The shared description-link fixture includes two X83 requests for publication checks. The first repeats position 01.01 at 01.02 and projects the referenced position number, title and description before the repeating position’s own text. The second refers to execution description 7, “Finish”, and projects its number, label and description before the position’s own text.

## Verification

- Libxml2 validated the two X83 inputs and four edited copies against the publisher’s 2026-09 X83 schema. Each input had a quantity-only edit and a local-description-only edit. ElementTree confirmed that the input XML matches each fixture and that `RefRNo` targets an `Item` and `RefPerfNo` targets a `PerfDescr`. Comparing the complete XML trees confirmed that each edit changed only its intended field and kept the reference declarations intact. A source replay without edits returned the original bytes.
- The exported ONLV invitations reopened with the expected descriptions. ElementTree independently checked the native `langtext` paragraphs against the expected description for each position and confirmed the absence of price fields.
- PDF.js extracted the visible invitation heading and the projected description within each position’s text. It also read the PDF’s Tendering attachment and confirmed that it contains the same position descriptions.

From the repository root, run [verify-links.mjs](verify-links.mjs) with Node 24 and `prepare`, then with `verify`. Place the publisher schema ZIP at `🗑️generated/lv.zip` beside the scripts and run [verify-links.py](verify-links.py) with Python 3 and `published`. The inputs and publications are under `🗑️generated/links`. Run the Python script without an argument to check the schema and native reference fields before publication.

## Browser review and source retention

The [interactive checks](verify-links-ui.mjs) opened both source examples and their ONLV, E1S, CRBX, Layout and PDF transfers. In Chrome, 24 combinations passed across German at 375 pixels and English at 1280 pixels. Each check reviewed the position in the import dialog, saved a separate project, reloaded and compared the exact text visible in the page preview. For X83, both locales showed the warning about independent descriptions. The same browser rejected nine malformed examples in each locale, including a cycle, a missing target and conflicting links. The previous project's position was still present after each rejection and reload.

Run the browser script from the Tender plugin folder with the tested static site directory as its argument after preparing the documents above. The links folder and the static site directory must have the same parent.

The [reader tests](../../../../../../../✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-description-links.test.mjs) cover references in priced X80, X81, X82, X85, X86 and X87 examples, X84 price application to X83, forward links, cross-category scope, chains, wrong target kinds, and duplicates. The reader limits expansion to 64 links along a path and 16 MiB of added UTF-8 text across a bill. Linked positions retain their own quantities, units, prices and titles.

The [paired alternative tests](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/gaeb-alternative-reference.test.ts) exercise a modified X85 position whose entire description is a local RefRNo. Libxml2 validated this example against the publisher X85 schema. A position marked Identical must match the request after link resolution. The browser and [Rust decoder](reference-native.md) both check the description before restoring request fields.

## Limits

The common tender stores resolved wording as independent text. Editing a shared source does not automatically change all occurrences. Keep the original in History to retain native XML references. An original-file update requires consistent text on every affected position. Rewriting a referenced prefix independently is refused. Fresh exports carry the resolved scope as text. References to other bills and arbitrary vendor-specific link syntax remain outside this check. See the [initial audit](reference-audit.md) for the risks addressed by this work.
