# Layout Original Receiving Chain — 2026-12-10

LayoutSnapshot Pack encodes one generic Record from LayoutSnapshot::__dsl_spec through pack_rt::encode_document; its protocol file does not declare a separate LinkRecords section. The current RetainedRecordReceiving::admit_document constructs a whole FieldValue record and exposes no selector or skip mode, so a link-only visitor cannot safely be obtained from it without new bounded parser, integrity and partial-owner retirement support. No unverified selector was added.

The typed receiving chain now includes ImageLink, GridSettings, TextStyleRun and TextStory. Native tests use the actual OriginalSnapshotRecordReceiving on individually framed records, including a nested style table, wrong source identity, complete paid retirement and partial-receive cancellation. These are standalone record predecessors, not LayoutSnapshot Pack traversal or document identity proof. The independent SQLite oracle matched selected link, grid and nested story values; it did not exercise the native Pack receiver. Rust tests were not run; no native build was started.

Full receiving still requires nested Layout records and variants, drawing-member and dictionary/link owners, and a funded complete pair job with frontier/session authority.
