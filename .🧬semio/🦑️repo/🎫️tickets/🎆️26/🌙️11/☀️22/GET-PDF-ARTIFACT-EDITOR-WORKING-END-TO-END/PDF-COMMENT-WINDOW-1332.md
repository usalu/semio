# Comment windows keep the right rows and annotation targets

A document page after the last comment used to send the Comments panel back to its first 40 comments. Rendering also copied every stored author and comment body, and looked up each visible annotation again. The fixed panel scans annotations in their existing order, counts all comments, and holds up to 40 references. It anchors to the next page with comments and backfills from the end when fewer than 40 rows follow. The selection payload keeps the original page and annotation slot, even when links and comments are interleaved. Only visible labels are assembled, directly into the byte-bounded UI text buffer.

The two targeted source checks failed before the change and passed after it. pypdf and PyMuPDF independently agreed on the true annotation slots and visible endpoints of six input PDFs. The new native unit covers page anchors, tail backfill and slot identity. The pinned Rust compiler parsed the product source and type-checked the extracted window and test against small model stubs with code generation disabled. The native package test and live panel still need release admission. The localized Previous and Next buttons now expose every comment, including documents with one densely annotated page. They update only the Comments body, and a real page change returns the list to its automatic anchor. Both transient schemas carry the optional local offset. Twelve neutral PDF fixtures passed after adding explicit paging, including a partial final range, a shortened document and an interleaved next-page anchor. The broader runtime and live-browser checks are pending. Scrolling and zooming within the same page do not repaint the page-relative lists.

- [Automatic window fixtures](comment-window-vectors.json)
- [Explicit paging fixtures](comment-navigation-vectors.json)
- [Paging and local transient checks](comment-pagination.test.mjs)
- [Canvas page-change check](comment-panel-navigation.test.mjs)
- [pypdf and MuPDF oracle](comment-window-oracle.py)
- [Source regression gate](comment-window.test.mjs)
