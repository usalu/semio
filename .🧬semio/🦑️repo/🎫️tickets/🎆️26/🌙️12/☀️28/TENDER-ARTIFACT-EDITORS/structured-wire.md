# GAEB structured position descriptions

The seven shared fixture descriptions were embedded in a GAEB DA XML 3.4 X83 position's `DetailTxt`. All seven validated against the publisher's 2026-09 X83 schema with libxml2. ElementTree independently checked the original table and list markup, the invitation phase, and the absence of unit prices. The publisher's schema requires `span` around paragraph text and permits row and column spans on `td`. [GAEB schema archive](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip)

The browser codec reproduced each fixture's expected text exactly. The fixtures cover table headings and cells, multiple paragraphs in a cell, empty cells, row and column span indicators, ordered starts and nesting, continuation lines, and line and page breaks.

All seven X83 fixtures were published and reopened as an unpriced ONLV invitation, Layout document, and PDF. ElementTree checked the native ONLV paragraphs and absence of prices independently of the ONLV reader. JSON inspection located the exact Layout description in a visible frame. PDF.js checked the visible text in reading order with normalized whitespace and verified the exact description in the attached Tendering document.

## Swiss fixed-width checks

The direct E1S trial originally stripped indentation from nested tasks and omitted an empty line after a page marker. Browser and native writers now emit an explicit type 3 record for each line in a nonempty description. Both readers keep leading spaces in modern description fields. Blank type 3 records are retained for Tender-authored streams identified by their producer fields. In external streams, blank variables can stand for unused placeholders and continue to be skipped.

All seven examples passed browser projection from X83 to standalone E1S and CRBX. Python independently read the ZIP members, checked the G record text starting at column 93 and compared each trailer count against the actual records. CRBX retained invitation status. E1S alone cannot carry all project metadata. The browser test also revised and reopened descriptions with new indentation and paragraph breaks. All 35 standalone Rust SIA tests passed, including every shared example in both formats. See the [native XML tests](rust-structured-text.md) for the other readers.

The [browser verifier](verify-structured-ui.mjs) opened the first sample in six formats. It tested the import review, separate project creation, reload and page preview in German at 375 pixels and English at 1280 pixels. All twelve cases retained the exact visible lines, spacing and indentation. The description fit its page column. Run this script from the plugin directory with the path to the built site beside the generated structured-text folder.

## Scope

The common description is plain text. Rows contain a vertical bar between cells. A slash separates multiple lines inside a cell. A marker such as `[2x1]` means the cell spans two columns and one row. The conversion retains list numbers and uses indentation for nested entries. These indicators aid reading. They do not reconstruct an editable source table, styles, or page geometry. E1S wraps after 60 columns, allows at most 99 variable records per position and strips padding on the right. Files that need the original markup should retain the source in History.

## Reproduction

Run the [publication verifier](verify-structured-publications.mjs) from the repository root with Node and the argument `prepare`, then with `verify`. Place the GAEB schema ZIP at `🗑️generated/lv.zip` beside the scripts and run the [wire verifier](verify-structured-wire.py) with Python 3 and the argument `published` to validate the generated X83 inputs and inspect their published ONLV content.
