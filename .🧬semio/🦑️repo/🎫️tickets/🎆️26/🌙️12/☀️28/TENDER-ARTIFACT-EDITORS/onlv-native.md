# Native ÖNORM request editing

The existing `s.tender.onorm@1/*#editor` opens `.onlv` files through one natural-file registration. It reads the original bill phase when saving a revision. An unchanged document returns the original bytes. Supported unpriced Ausschreibungs-LV revisions stay in that phase, with no price, VAT or totals and with the required `nichtangeboten` position marker. Enter zero unit prices and zero VAT for an unpriced request. The current issue date is used for new undated files. Revisions retain the source’s issue date when the document date is empty.

The request writer produces A 2063-1:2021 XML. Native request editing requires exact regeneration of the original projection. This guard protects bidder deadlines, specialized commercial terms, formatting and other data beyond the shared Tender model. Use Tendering to save an edited shared projection when native ONLV revision is refused, and keep the original ONLV file separately. Offer, draft, contract and other ONLV phases can be opened as projections and copied verbatim. Editing those phases and saving back to ONLV is refused. New ONLV documents created from a source-free Tender snapshot use the cost-estimate phase.

## Verification

Eleven Rust codec tests passed. The browser writer independently produced four requests and four bids, with and without their Semio companion. Rust reopened and preserved every original byte on unchanged saves. Rust reproduced and edited three of the requests. It refused edits to the bare nested request because its paragraph whitespace cannot be reproduced from the standard-only projection. It refused all four bid revisions. ElementTree verified the edited quantities and unpriced position data. Libxml2 validated the Rust-edited request against the Austrian Standards A 2063-1:2021 ONLV schema. [Browser exchange evidence](onlv-phases.md) covers the related browser workflow.

All 24 native Hub Tender component tests passed on macOS, including the ONLV editor’s unchanged and edited saves and descriptor freshness. The existing ONLV registration and descriptor remain current. A mounted desktop session and WASM execution remain unverified.

The neutral test case resides in `🧪️request.json` in the ONLV artifact. Set `ONLV_CROSS_DIR` to the directory containing the browser fixtures described above to run the cross-implementation check and `XSD_DIR` to a scratch directory to retain the output. Pass the native `rust-request.onlv` and the publisher schema to [the independent verification script](verify-native-onlv.py).
