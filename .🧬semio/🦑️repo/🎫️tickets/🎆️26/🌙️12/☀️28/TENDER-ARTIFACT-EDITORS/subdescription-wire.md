# GAEB subdescription exchange

In GAEB DA XML 3.4 X83, a group of `SubDescr` elements begins with a `SumDescr` marker. Each subdescription requires `SubDNo` and `Description`. The X83 schema allows a subdescription quantity with an optional unit, and the common schema limits subdescription numbers to 1–99. [GAEB DA XML 3.4 publisher schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip)

The first fixture includes two subdescriptions with quantities and units. The second includes a detail-only subdescription and a subdescription with a zero quantity and no unit. Both keep the parent quantity of 1.5 m² and their source order. The first fixture preserves the source number `03` and shows it as `[#3]`.

## Verification

- Libxml2 validated both inputs and their four edited copies against the publisher’s 2026-09 X83 schema. ElementTree confirmed that the native subdescription elements match the shared fixture and that each input has the parent detail, parent quantity and `SumDescr` marker.
- Replaying each X83 without edits produced the original bytes. The parent quantity and parent detail edits reopened with the expected values. Comparison of the full XML trees confirmed that each edit changed only its target field and preserved the native subdescription elements.
- Both ONLV invitations reopened with the expected parent quantity and full description. ElementTree independently confirmed the native long-text paragraphs and the absence of price fields. PDF.js confirmed the description on the printed invitation under the correct position and in the embedded Tendering document.

From the repository root, run [verify-sub.mjs](verify-sub.mjs) with Node 24 and `prepare`, then with `verify`. Place the publisher schema ZIP at `🗑️generated/lv.zip` beside the scripts and run [verify-sub.py](verify-sub.py) with Python 3 and `published`. Run the Python script without an argument to validate only the source fixtures. The inputs and publications are under `🗑️generated/sub`.

## Price and response checks

The [independent XML verifier](verify-sub.py) also validated the original and revised X82 estimate against the publisher's 2026-09 schema. Repricing the parent from 2.67 to 8.52 at quantity 1.5 changed its line value to 12.78 and the bill net to 32.78. The two subordinate XML elements remained equal after canonicalization. Their quantities do not add a second billable amount.

The [reader tests](../../../../../../../✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-subdescriptions.test.mjs) cover X80 through X82 repricing, referenced scope, subordinate response flags, quantities and the six price component fields. A subordinate price or required response triggers a commercial warning. The separate review retains the stated figures and flags. Unsupported prices stay outside the description. X84 subordinate prices and quantities cannot update a request through a standard price merge. See [native checks](subdescription-native.md) and the [initial audit](subdescription-audit.md).

## Interactive checks

After preparing the wire documents, run [verify-sub-ui.mjs](verify-sub-ui.mjs) from the plugin directory with the path to the static build next to the generated sub directory. In Chrome, both examples passed import and page preview after saving a separate local project and reloading. The checks compared the exact parent description in X83, ONLV, E1S, CRBX, Layout and PDF. All 24 combinations passed in German at 375 pixels and English at 1280 pixels. Eight malformed examples in each locale left the saved bill unchanged. Both locales showed the explanation of the required response and disabled project creation until the simplified estimate checkbox was selected. The two response examples, with and without a title, also passed X83 schema validation.

## Scope

The common tender records the numbered work, original quantity token, unit and requirements as parent description text. Numbered entries are independent of the bill's numbering scheme. They are not additional positions. Fresh exports retain the text. Keep the original in History to preserve separate XML elements during supported parent revisions. The original-file updater refuses a changed subordinate block. Independently priced or bidder-completed subordinate fields still require a dedicated native workflow.
