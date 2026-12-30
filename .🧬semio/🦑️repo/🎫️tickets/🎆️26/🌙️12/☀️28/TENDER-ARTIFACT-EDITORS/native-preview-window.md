# Native Tender preview windows

The read-only viewer discarded the host's tree requests and always used the first unhosted window. Both the read-only viewer and the editor's Preview now pass the host's viewport and expansion state to the shared document window kit. The kit requests page text only for expanded pages in its current section slice. Tender keeps its existing sixteen-position page layout, commercial warnings, invitation view, totals and VAT breakdown. The GAEB X85, X86 and X87 headings are projected only when their first page is opened.

The isolated Rust projection suite passed all five tests against the real Tender model. A shared fixture checks random access to the third position page, warning placement, the closing VAT page and an invalid ordinal. The [independent Decimal.js oracle](verify-preview-window.mjs) confirmed the same fixture's position offsets and CHF 143.05 gross total. Rustfmt parsed the viewer, editor, document kit and Hub test sources.

The Hub regression requests only the third page through a real `TreeWindowRequest` and checks that the first-page producer is never invoked. Running that mounted test still requires the coupled native build. No live rendering or performance measurement has been completed. The existing Tender release process remains alive and memory-queued, and the publishing checkout contains the previous standalone site.
