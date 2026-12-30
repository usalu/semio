# Tender release checks

The static site is in [tender.semio-tech.com](../../../../../../../../tender.semio-tech.com) in the sibling workspace at `/Users/ueli/Documents/tender.semio-tech.com`. It retains the existing CNAME and README. No commit, push or live deployment was performed. The site uses relative assets and requires HTTP on localhost or HTTPS on Pages. Pages can serve the repository root directly. The entry points after publication are [Tendering](https://tender.semio-tech.com/?editor=tendering), [GAEB X80](https://tender.semio-tech.com/?editor=x80), [GAEB X81](https://tender.semio-tech.com/?editor=x81), [GAEB X82](https://tender.semio-tech.com/?editor=gaeb), [GAEB request](https://tender.semio-tech.com/?editor=x83), [ÖNORM estimate](https://tender.semio-tech.com/?editor=onorm), [ÖNORM invitation](https://tender.semio-tech.com/?editor=onormRequest) and [SIA](https://tender.semio-tech.com/?editor=sia).

Read [Pages installation checks](pages-install.md) before publishing. The commit must include the eight untracked assets as well as the modified files.

## Release scope

The staged Pages build supports interactive editing and the exchange profiles described below. Keep original files when transferring information that falls outside the common tender model. The checks do not certify every vendor variant or guarantee lossless conversion between arbitrary standards documents. Read the exchange boundaries below before relying on a converted tender. No commit, push or live deployment was performed.

The Hub release before the [Swiss VAT refinement](sia-tax-presence.md) passed 20 open, save and close cases in each of Node and Chrome using one guest per document. The twelve profiles and eight larger cases include four 1,000-position files. Keeping all 20 files open together under one operation in the stress probe exceeded the shared budget. See [guest results and limits](guest-large.md). The full Hub component and standalone test targets passed Windows and Linux cross-compilation checks. Installed desktop sessions remain unverified.

The Pages build includes [queued file launches](pages-install.md), [portable filenames](download-names.md) and [Finder metadata handling in CRBX](crbx-finder.md). All 35 standalone native SIA tests passed. The [native XML tests](rust-structured-text.md) passed for GAEB and ONLV. The Hub component checks predate the structured text changes. The Hub release checks include the Finder changes and predate the latest [native bid VAT handling](native-vat-presence.md). The standalone Pages build was verified independently.

## Position types and grid editing

Positions can be base, optional (with or without total), alternative or note. See [the shared contract](position-types.md), [the format mapping](types-codecs.md) and [the interface and documents](types-ui.md). The table supports cell ranges, paste, fill and bulk actions ([grid](grid.md)). Subdescriptions of X80 to X83 can be edited in their existing fields ([details](subedit.md)). [Interface fixes](ui-fixes.md) lists the corrected audit findings.

Limits: the optional and alternative elements in ONLV were not checked against the official schema. Plain E1S has no verified marker for optional work, so other software counts it as regular. Reading GAEB serial number 0 as the base position is a convention. XLSX formulas were not evaluated by another spreadsheet engine. Layout files exported before the number format change are refused on import.

## Reproduce

From `✏️s/🔌️plugins/📑️tender` with the workspace toolchain, run `repo tools exec node -- test.mjs "../../../../tender.semio-tech.com"` to type-check, run tests, build and test the published files locally. The browser test uses Chrome and accepts a Playwright channel via CHROME_CHANNEL. Run `repo tools exec node -- build.mjs "../../../../tender.semio-tech.com"` for the static build alone. Both scripts resolve paths from the plugin folder. No application server or remote document service is required. Native Node and Cargo were used when shared scheduling waited for capacity.

## Publication and bid handling

See [position pagination and supporting files](publication-review.md), [PDF continuation pages](pdf-pagination.md) and [Swiss VAT verification](sia-tax-presence.md). A price-only Swiss bid inherits the bill's VAT. Check the rates shown in the ranking and bid review before applying them. An explicit zero in the reply overrides the bill's rate. Keep the original documents and explicitly select drawings and attachments for each new publication.

## Browser verification

See [paged previews and full-bill printing](preview-print.md) for the filtered print regression, direct row navigation and German decimal formatting. Printing from a filtered Positions list includes the entire bill. The [1,000-position checks](native-large-files.md) also cover PDF and Layout from all four formats.

- Strict TypeScript, 852 model, format, review and transport checks, and five dev route checks passed. The English and German examples each exercised 100 two-stage exchanges across Tendering JSON, GAEB X80, X81, X82, ÖNORM ONLV, SIA CRBX, PDF, Layout, XLSX and CSV. The fixtures cover a shared bill of quantities. These results do not imply lossless conversion of arbitrary source files.
- Chrome opened the actual static files over HTTP. Playwright exercised direct editor URLs, editing, search, bid review and comparison, pricing, project isolation, undo and redo, history, recovery of a conflicting draft in another tab, offline reload, malformed input, export and reimport previews, browser print, English desktop and German phone layouts. Axe checked WCAG 2 A and AA rules through 2.1 on those two views, the price comparison, costs, document preview and position editor. The large-document case imported 10,000 rows, searched for the last item and checked the downloaded document field by field.
- Projects and event histories stay in browser storage on that origin. Import can optionally retain the exact original file in version history. The byte-for-byte recovery test passed after reload. Open another tab in the same profile to share changes. A conflicting save offers a download and retains a copy under History when storage is available. Clearing site data removes local work. Download Tendering JSON for portable storage. Bid comparisons begin in memory. Use **Bids → Save locally** to retain the original offers and preferred bidder in this browser profile. These private snapshots are independent of project file exports and peer sharing. Direct sharing requires explicit pairing and review. There is no account service, automated cloud synchronization or remote backup.
- Runtime verification ran on macOS. The [platform checks](platforms.md) include cross-compilation. Native Windows and Linux execution, devcontainer operation, real phones and the installed Safari application remain unverified. Imported files are limited to 32 MiB, with separate bounds of 65 MiB for CRBX and 130 MiB for portable project archives. The worker parses XML with depth and node limits. Cancellation terminates the worker. Chrome exercised cancellation, bid metadata transfer, session draft recovery, and live line, section, tax and total updates before commit. The PDF proof uses the exported page geometry. The large PDF test covers 4,000 rows, independent PDF.js parsing and damaged attachment references.

## Export and reimport checks

See [editable export packages](export-package.md) for priced copies, exact file recovery, and the localized comparison report.

See [export copies](export-copy.md), [numbering checks](export-numbering.md) and [unit checks](export-units.md). The browser can prepare a modified copy for representability constraints without changing the open project. Rounding, changing a unit label, new numbering and shortening text can alter the meaning of a request. Review the actual projected rows and totals before use.

See [export verification](inspection.md), [XML encoding and reimport](xml-transport.md) and [externally edited CRBX files](sia-reimport.md). The browser compares the actual export with the source bill before download. Standard-only previews cover supplemental XML and CRBX data. File order can shift after format changes. A successful local comparison cannot establish equivalent behavior in every external editor. Native host support differs from the browser.

## Currency conversion

See [conversion and checks](currency.md). The browser requires an explicit rate before changing the currency of priced projects through Project details. It previews rounded unit prices and totals and records the quote in local history. SIA export can open this workflow with CHF and two decimal places fixed. No market data is fetched. Concurrent price changes in a different currency block automatic reconciliation.

## GAEB phase and catalogue checks

[Subdescription checks](subdescription-wire.md) cover nested work and quantities, parent repricing, source XML revisions, commercial review and 24 preview cases. All 43 standalone Rust GAEB checks passed. The Hub component checks predate subdescription projection.

[GAEB description references](reference-wire.md) covers X83 repeated positions and performance specifications, original XML revisions, X84 pricing and X85 comparisons. The browser transfers resolved wording as independent text. Retain the original for native links. [Native reference checks](reference-native.md) cover the standalone Rust decoder. Hub component checks predate these changes.

See [GAEB catalogue estimates](gaeb-catalog.md), [XML evidence](gaeb-phases.md), [native reader and writer](gaeb-native-phases.md) and [native profiles](native-phase-profiles.md). X80 and X81 include pricing by default. Optional price omission and selectable catalogue scenarios are browser features. The native editor uses the projected explicit or mean unit price.

## ÖNORM requests and bids

See [bid VAT and transfer](bid-vat.md) for checked mixed-rate GAEB and ÖNORM offers, review, comparison and workbook checks.

See [ONLV exchanges](onlv.md) for request storage, bid transfer, mixed comparisons and prior local record limitations.

## Saved GAEB requests

See [saved requests](issued.md) for the X83 archive, X84 comparison, price transfer checks and Excel verification. Saving a request is optional. It is local to this browser profile. A saved comparison retains its own copy even after deleting the separate request entry.

## Bid comparison

See the [bid workflow and checks](bid-workflow.md), [Excel report](bid-report.md), [GAEB identity and validation](bid-identity.md) and [initial lifecycle audit](bid-lifecycle-audit.md). The browser provides local named comparison snapshots, downloadable original offers, ties and preferences, read-only quotes, paged price changes and a separate Excel comparison. Applying an earlier comparison requires rechecking all files against the active revision. Tests include a request change from a second tab during review and a separate project in the same profile. The three independently checked BVBS files contained commercial conditions outside the automatic price transfer profile. File dates are not evidence of receipt. Marking a preference never sends an award.

## Commercial reports in PDF and Layout

See [publication workflow and volume tests](commercial-print.md). Source reports include the original file and its attachments. They preserve the submitted amounts separately from editable estimates. Review the entire source before sharing a report.

## Source commercial review

See [commercial review](commercial-review.md) for the read-only workflow, field filters, original downloads and localized Excel report. See [VAT by position](position-vat.md) for editable estimates, the original 81 exchange checks and the additional [Swiss set matrix](sia-set-release.md). Specialized payment terms and inconsistent rate schedules still require source review.

## Supplier schedules

See [supplier table mapping and tests](vendor-tables.md) for worksheets, column choices, quantities and prices, formula limits, and simplified estimates.

## Swiss quotations

See [Swiss quotations](sia-quotations.md), [multi-rate requests and bids](sia-set-quotations.md) and [separate supplier responses](sia-reply-comparison.md) for bid export, price comparison, local archiving and scope.

## GAEB X85 alternative bids

See [referenced X83 and X85 pairs](reference.md) and [independent alternatives](alternative.md).

## GAEB X86 orders and X87 confirmations

See [confirmation workflow, independent checks and limits](confirmation.md).

[Order publication in PDF and Layout](order-publication.md) includes embedded source recovery, preview and revision behavior, cross-format checks and 10,000-position timings. The X86 editor publishes the complete order. Ordinary bill exports omit contract fields.

See [standard XML comparison and exact order project copies](order-copies.md). All project ZIPs now require member digests. Prototype original-only archives without digests are outside the current format.

See [native order editing and validation](native-order.md), [browser and Rust exchange](cross-x86.md) and [order creation, editing and limits](order-release.md) for priced orders, separate contract data, bill transfers and original XML edits.

## Exchange boundaries

[Structured position descriptions](structured-wire.md) covers seven schema-validated GAEB X83 examples transferred to ONLV, E1S, CRBX, Layout and PDF. Browser and native readers preserve table cell boundaries and ordered and nested list labels as plain text. Original rich formatting is outside this projection.

See [Excel workbook verification](spreadsheet.md), [GAEB and ÖNORM evidence](xml.md), [SIA exchange](sia.md), [Layout and PDF](pages.md), [decimal checks](decimal.md) and [native schema](native-schema.md). The earlier [integration audit](integration.md) records issues identified during development. The later format reports describe which issues were resolved.

GAEB 90 (D81 to D86) and GAEB 2000 (P81 to P86) are left out of this build until their sources are cleared, see [the open decision](legacy-gaeb-decision.md). Opening one asks for GAEB DA XML.

GAEB supports the tested DA XML X80, X81, X82, X83, X84, X85, X86 and X87 workflows. X83 omits prices. Applying X84 prices requires a matching request. A parsed incompatible X84 can be viewed read-only. ÖNORM export targets A 2063-1 ONLV 2021. The browser transfers selected native XML graphics and supporting files. Rich text, arbitrary attachments and specialized commercial conditions can exceed the shared bill model. Priced GAEB estimates and ÖNORM ONLV estimates support checked position VAT. Checked X84 and ONLV bids can carry position VAT. Each SIA file represents a single effective rate. The browser and native editor can group several files into a [checked ZIP](sia-set-release.md). SIA export targets CHF E1S and CRBX. By default, the browser CRBX archive includes a complete native copy as a ZIP comment or JSON attachment. Other software can discard this copy. Published schemas and independent samples were used for validation. No certification is claimed.

The [commercial tests](xml-commercial.md) cover GAEB prices, request quantities, totals and incompatible conditions. Affected imports require explicit agreement to open a simplified estimate. Its total counts every priced line and can differ from the contractual amount. Review all warning pages before using it. For these simplified estimates, X84 bid generation and price merging are disabled. Keep the original file.

The shared optional `commercial` array keeps the actual notices through editing, local history, review, peer exchange and portable archives. The browser codec suite compared the complete document, including notices, for all 100 two-stage combinations of the ten priced formats and all 144 combinations of the twelve unpriced formats. The set covers Tendering, GAEB X80, X81, X82, unpriced X83, ÖNORM ONLV estimates and invitations, SIA CRBX, Layout, Tender PDF, CSV and XLSX. The E1S writer rejects estimates with warnings because the standalone records have no supported carrier. Use CRBX for that case. Generated Layout and PDF pages identify simplified estimates. Normalized XML and CRBX carry extra information for Semio. Other tools can remove or ignore it. A warning is advisory and does not authenticate either prices or the document.

See [spreadsheet round trips](spreadsheet-commercial.md), [native commercial data](native-commercial.md), [ONLV comparison](onorm-commercial.md) and the [SIA audit](sia-commercial-audit.md). Native X82 now checks phase, duplicate bill and pricing fields, VAT allocations, catalog mean prices, optional and discounted lines and stated totals. Changing a price in an exported X82 while leaving totals unchanged recovered the new price, both mismatch notices and the original warning. The [SIA vendor checks](sia-vendor-fidelity.md) cover 37 independent files, all unpriced. They provide no independent priced-vendor guarantee.

Layout's own engine reads the exported documents, round-trips them and lays them out without overset text ([details](native-types.md)). After the [Layout audit](layout-audit.md), the browser verifies the native Layout representation, reads supported story edits and refreshes totals through History. See [Layout text flow and page rebuilding](layout-flow.md) for the correction to the text frame geometry, font measurements, overflow checks and how to preview a new page grid while retaining position graphics.

PDF import restores the attached tender from PDFs generated here. Supported embedded bills in other PDFs can be opened individually. Changes to visible page content cannot be recovered as tender edits. A PDF.js test checked text extraction and rendered ink for Latin, Greek, Cyrillic and CJK samples with a registered CJK font in the test renderer. The export uses embedded glyph masks for characters outside the base font. Their appearance depends on fonts available on the exporting device. Bidirectional shaping, all scripts and print quality at every scale remain unverified.

## Shared build repairs

The worktree had missing command ingress behavior, protocol exports, UI dimensions, replica-tier fixture families, catalogue declarations and an MCP resource. The repaired build passed 18 ingress tests, 40 replica-tier tests, 12 TypeScript vectors, two catalogue checks and 53 MCP tests. A locally compiled repo MCP server read the goals resource successfully. The system installation was left intact. Native compilation also exposed inconsistent clipboard results, a moved tool-lease import and a missing document-pinning operation. These were aligned with current callers and storage APIs.


## Browser operation

Start with the included project, open an existing file or create a project from the sidebar or Settings. Enter quantities and prices directly in the grid. Paste one numeric column or a quantity and price block beginning at a quantity cell. Review the projected total and apply the block in one step. The export dialog flags unpriced lines, missing units and duplicate codes. Select a note to open its position. Browser print, downloadable PDF and Layout provide separate presentation options.

The Pages build contains `.nojekyll`, `index.html`, `style.css`, `mark.svg`, `app.webmanifest`, `app.js`, `worker.js`, `offline.js`, `pdf-renderer.js`, `pdf-worker.js`, `pdf-license.txt`, `tendering.schema.json`, `gaeb-order.schema.json`, `sia-replies.schema.json` and `sia-set.schema.json`. The app manifest exposes editor shortcuts and file handlers in supporting browsers. Installation through a real OS file manager has not been tested.

## Native host

The plugin owns four artifact identities. The native integration below supersedes the earlier [host registration notes](registration.md).

See [GIS dependency repair](gis-transfer.md) and [GIS overlay resolution](gis-overlay.md). The host build resolved those packages. Their GIS behavior needs separate testing.

## Native integration

The shared tender document has one storage codec. When multiple artifact kinds share the same schema the runtime consults explicit codec bindings for that schema. Individual artifact kinds retain their own editor selection. The development playground opens Tendering with the lakeside-pavilion example. The deployment directory is 🧾️tender because the standard documents extension already occupies the other deployment emoji.

See [component release checks](tender-wasi.md), [editor surfaces](guest-mount.md) and [natural files](guest-open.md) and [multi-page input](guest-large.md).

See [structured authoring and paired-file checks](native-authoring.md) for editing project details, inserting and moving positions, and opening an X83 invitation together with an X84 bid or a dependent X85. These commands apply to all twelve native editor profiles.

The native table and preview share the Tendering model. Its natural file profiles cover Tendering JSON, GAEB X80, X81, X82, X83, X85, X86, X87, ÖNORM ONLV, SIA E1S, SIA CRBX and mixed-rate SIA sets. Unchanged imported standards files retain the original bytes. Edits regenerate the corresponding exchange representation for supported files. For a standards file with commercial warnings, the native editor allows revisions only if its encoder reproduces the original bytes exactly from the original projection and the edited document retains all original warnings. Otherwise use Tendering JSON to keep the edited document with its warnings. Preserve originals separately for fields beyond the shared model. The direct native file and JSON projection limits are 2 MiB each. Cell drafts are limited to 16 KiB and JSON drafts to 64 KiB. Command encoding, Store history and mounted documents have separate limits. See [large files and reversible edits](native-large-files.md) and [cell previews](native-position-window.md). See [Swiss quotations and save checks](swiss-host.md) and [GAEB and ÖNORM bid review and copy export](native-bids.md). Layout, PDF and spreadsheet conversions are browser workflows.

See [desktop integration and remaining failures](desktop-routing.md), [GAEB](native-gaeb.md), [ÖNORM](native-onorm.md), [SIA](native-sia.md) and [exchange fixtures](native-fixtures.md) for codec tests and publisher or vendor evidence. The [native UI](native-ui.md), [native audit](native-norms.md) and [browser audit](browser-audit.md) describe earlier checkpoints. The [WebAssembly checks](tender-wasi.md) cover descriptor and shared document operations in Node and Chrome. Mounted desktop behavior, full standards coverage and independent production acceptance remain unverified.

See the browser release checks below for the 10,000-row timings. The [native invitation checks](invitation-native.md) cover JSON, GAEB X83, ÖNORM requests and Swiss CRBX.

The desktop component passed all 53 tests against the live framework of 2026-12-28 with the regenerated descriptor installed. Its release build opened all four editors in Node and Chrome. The surrounding desktop shell was not opened. See [the native status](native-types.md). The [profile registration report](native-phase-profiles.md) covers catalog status.

The standalone native suites passed 13 Tendering, 48 GAEB, 23 ÖNORM and 37 SIA tests. The shared fixtures include five independent structural checks within the browser verification suite. This evidence applies to the tested profiles and fixtures only.

## Matching illustrations to positions

See [assignment review](graphic-matching.md), [CRBX position metadata](sia-position-files.md) and [native revision checks](native-position-links.md). Graphics can be matched across supported illustrated profiles using exact codes. Check destination titles and review any manual assignments. CRBX position associations use optional Semio metadata that other tools can discard.

## Printed graphics

See [printed graphics and exchange](printed-exchange.md) for image assignment, editable Layout frames, printable A4 details and preview limits.

## Position graphics and supporting files

[File review](file-library.md) covers search and cancellation with 137 supporting files. [Inventory checks](attachment-inventory.md) cover the ZIP32 member limit and deferred extraction.

See [saving selected supporting files during import](import-files.md) for all 98 two-stage exchanges, browser checks, opt-in local saving and limits. [XML media counts](xml-attachment-count.md) now cover the GAEB and ONLV bill readers.

See [workflow and verification](graphic-transfer.md), [PDF supporting documents](pdf-supporting.md) and [saved request integrity](issue-integrity.md). Files sent with a bill require deliberate selection. Earlier saved requests without a fingerprint cannot be verified.

## PDF exchange and invitations

See [standalone and cross-implementation invitation exchange](invitation-standalone.md), [invitation publication checks](invitation-pages.md), [PDF packages](pdf-packages.md), [invitation checks](invitation-guards.md) and [exact amounts](precise-pages.md).

## Local PDF viewing

See [viewing and verification](pdf-preview.md), [page controls](pdf-view.md), [renderer scope](pdf-renderer.md) and [development routes](pdf-variant.md). PDFs without a valid Tendering payload open read-only.

## SIA exchange by VAT rate

See [Swiss workflow, limits and evidence](sia-set-release.md). Single E1S and CRBX files now accept one effective VAT rate across all items. The [desktop editor and browser](native-set.md) can exchange mixed-rate CHF bills as a Semio `.sia.zip` with independently usable single-rate CRBX files. The index contains the entire tender. The published package schema is included in the offline cache.

## SIA revisions after bidder pricing

See [preservation and limits](sia-reimport.md), [independent ZIP checks and cross-runtime imports](swiss-wire.md) and [Rust record preservation](SWISS-NATIVE.md). The browser can revise descriptions and units after an external bidder fills out a Semio CRBX package. Both implementations retain the price status and original record framing on the tested files. External structural changes, unsupported commercial conditions and stale attachment assignments are outside this verified workflow.

## SIA package attachments

See [attachment workflows](attachments.md), [preview formats and limits](attachment-preview.md), [archive verification](sia-attachments.md) and [native preservation](native-attachments.md). The common Tendering model does not embed these files. Keep the original package for subsequent edits.

## Retained originals and portable exchange

On import, select **Keep the original in History**. Open **History** or **Export → Original files and portable copies** and select the source revision. Download its unchanged file, apply supported price and quantity edits to the source, or export the current tender and that chosen original together. Keep the two files together when manually sharing unmodeled content. The original may contain confidential vendor data that the visible rows do not display.

Use [Project files and ZIP](project-files.md) to save selections in the browser or download a portable project with selected files, a retained original, or both. An invitation can also be saved without attachments. Estimates include their prices. The .tender.zip limit is 130 MiB with file selections, or 98 MiB with just an original and the bill. The bill can use 32 MiB and the original can use 32 MiB or 65 MiB for CRBX. See the [package contract and independent checks](project-package.md) and [IndexedDB verification](file-set-storage.md). Ordinary Tendering JSON still contains bill fields only. File retention on import is opt-in.

The browser can return a source document with supported financial and descriptive edits. See [GAEB and ÖNORM edits](xml-editing.md) and [IfA18 and CRBX edits](sia-editing.md). X83 requests can receive quantity and supported position text edits. They cannot carry prices. Editing a retained file requires the source structure to remain compatible. It checks the projection after editing and refuses ambiguous transformations. See [XML preservation](xml-preservation.md) and [SIA preservation](sia-preservation.md) for precise restrictions, official XML checks and the independent ZIP check. This capability is separate from the native host's regeneration after changes. Retained originals can contain information that another standard cannot represent.

## Browser release checks

See [memory-only navigation protection](memory-only.md) and [unsaved comparisons](data-loss-review.md).

The [persistence audit](persistence-audit.md) describes the initial failures. The new tests cover deferred refresh on blur, invalid numeric drafts after reload, stale drafts after another tab saves, explicit application or dismissal, and accessing conflicting copies from History after reload. Numeric drafts stay in session storage within the tab. Closing the tab can remove them. Original bytes are committed alongside the revision as a separate ArrayBuffer record to avoid WebKit's File storage failure. Reading history does not fetch original payloads.

Set TENDER_BROWSER to chromium, firefox or webkit when running the test command. Chromium uses Chrome unless CHROME_CHANNEL is set. Other engines require Playwright's matching browser binaries. The clipboard test dispatches a paste event with a DataTransfer object. It does not use the system clipboard. Chrome generates a print PDF and the other engines exercise print media emulation. Each engine also exercises the application's own PDF download and import.


## Shared review

Open **Share project** from the sidebar or Settings. Create an invitation, exchange the two codes through a trusted private channel, and connect. Codes contain connection details. Verify who you are pairing with before sending. The host chooses **Send for review**. The first accepted bill opens as a new project on the receiving device. Subsequent exchanges compare both local copies with the most recently accepted proposal. Independent edits can be combined after review. Only the proposed state becomes the common baseline. To return your own changes, send the reviewed result back. Changes are acknowledged after local persistence. Closing the dialog leaves the session available. Disconnecting, switching projects or reloading ends it. The two sides retain their own accepted copies.

Each transfer includes the current positions and client data. Estimates also carry prices. [Invitation transfers](invitation-transfer.md) preserve unpriced status. The peer does not receive history, source files, other projects or separate unselected bids. Proposals are limited to 16 MiB. A conflict prevents automatic application. Save the incoming JSON or invitation ZIP separately or decline, edit and propose again. Concurrent proposals can require reconnecting. The workflow supports two people reviewing changes with separate local histories. It does not provide background live synchronization, a persistent shared room, a relay or an identity directory.

For a file exchange, choose **Export current revision** and record its revision number. Invitations download as .tender.zip and estimates as Tendering JSON. Import the returned ZIP or Tendering JSON. Choose **Compare with a saved revision** and select the exact revision sent. Check the changes and result before applying. This relies on stable row identifiers and the sender choosing the correct shared revision. Using the wrong revision can cause unrelated changes to appear in the proposed update.

See [transport](peer.md), [reconciliation](reconciliation.md) and the earlier [peer audit](peer-audit.md). The Chrome and Firefox suites and a mixed Chrome-to-Firefox run verified explicit pairing between isolated browser profiles, first-project creation, bidirectional updates, independent price and quantity edits, conflicting quantity refusal, disconnect and reload. The tests used the same Mac. Physical devices, remote networks and enterprise policies remain unverified. In this environment Playwright WebKit produced no host ICE candidates and direct pairing timed out. Use file review on networks or devices that cannot connect directly. All three engines passed the 10,000-row file review, including a conflicting return. Use TENDER_PEERS=1 for the direct pairing check outside Chrome and TENDER_PEERS=mixed with Chrome to pair it with Playwright Firefox.

The installed Chrome passed the transport tests. The optional Playwright Chromium headless shell timed out on this machine. For reproducible local testing use the installed Chrome with the default command. A separate generated headless-shell profile was removed after testing.

The current Pages build passed the full Chrome suite, including peer sharing and isolated offline caches, and the full suite in the installed Firefox 162. See [the Firefox findings](firefox-162.md). In the system WebKit view [every format was exported and imported again](verify-system-webkit.mjs); the eleven priced formats kept the same totals in one chain. The full suite was not run in WebKit. On an earlier build Firefox and the system WebKit view passed paired X83 with X84 and X85 imports, memory-only editing and offline subpath launch. On the preceding build Firefox and system WebKit passed the [invitation archive checks](invitation-transfer.md). Earlier runs cover [pending save and reload](swiss-host.md), [GAEB orders](order-release.md), [separate Swiss replies](sia-reply-comparison.md), [Swiss sets](sia-set-quotations.md), [single-rate bids](sia-quotations.md), [supplier tables](vendor-tables.md), [Layout](layout-flow.md) and [export packages](export-package.md). Their full suites and the mixed Chrome-to-Firefox peer check apply to an earlier build. WebKit pairing is excluded as described above. The accessibility check exercises the selected tab on hover. Timings are one run in milliseconds.

| Browser | Load 10,000 rows | Search last item | Download and compare |
| --- | ---: | ---: | ---: |
| Chrome | 245 | 26 | 141 |
| Firefox, earlier build | 333 | 21 | 179 |
| WebKit, earlier build | 238 | 19 | 164 |

A clean rebuild matched all fifteen staged files byte for byte, and those match the build the suite ran against. The original CNAME and README were left in place.

| Pages file | SHA-256 |
| --- | --- |
| .nojekyll | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| app.js | 23e8dee19fe69aa14f372046608e4ee7fbf08676333ecfce511d6956426ba324 |
| app.webmanifest | 652dddbc46c0db6fa2321e149b32f275512d117b01def7020170a9d0c26e725c |
| gaeb-order.schema.json | f4a67292c9e20342e0495de4996654df9da4294841b4e97d44ee9ac4dfcc0ba7 |
| index.html | 45d40bcd746c6f3e288f5c1914f75b8cd5bde10f415158e0da9e0b537219eb6d |
| mark.svg | bd4d8173ef953e540dba891aef8e7130ee4d4164aef536ece388c7ac47f5097e |
| offline.js | b3d8eb60893794d04b55a5f5212776b8a8c538586971b90a79109bc9031b52a6 |
| pdf-license.txt | 1b8394369d2c3f8ca3bd0d096cb8393fb70a63caa18bb7bed702878c5e16f405 |
| pdf-renderer.js | 4ed3f828647accaf513b4c8897b89b3b97fcac3668257349832c9a05e2baeb31 |
| pdf-worker.js | 52fadd5b81b6abd1eb665bab0c3749a8ad6a293fcb6ee9d9e0309f29d4f82619 |
| sia-replies.schema.json | 8f86ccad8a952fd66e4c0e92844f2d1039af0b2877d5d5031b76888fdcb3eaa6 |
| sia-set.schema.json | 51bbccbb356fa6d83f40557f5ccb5c21d59e7c1543c1a935e78ea2679efedcb2 |
| style.css | a12415e8fae2d5cd43b58adbce90e089c2f1746d3bdeeab3d82359eae6dfc092 |
| tendering.schema.json | e3a8eac33dd810380c0cb171cdd79237f6cf2d16a87e45287a54a9c106c7fed6 |
| worker.js | 405b84f6225617239ffaa7aad6d5b2ba1993dc565320f5b83e70d3e38028682f |
