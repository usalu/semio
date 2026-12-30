# Reusing the PDF Find query and scan state

The document index now retains the compiled query, prefix table and scalar-boundary scratch with each running search. It appends each page's hits to its existing result buffer instead of compiling a new prefix table and copying a temporary hit list for every page. The same retained scratch is reused across objects. Each object's match counter and folded offset still start at zero. A query change or case toggle replaces the scan and its prepared pattern.

The mounted-source check failed before the change and passed afterward. The JavaScript model uses reused scratch for the same compiled query across its 232,050 Find and 818,075 Replace cases. Both independent Python digests still match. Pinned Rust parsed the mounted index and matcher and type-checked the exact advance loop, matcher, a mixed-width fixture, and partial, zero-work and case-reset controls. No executable native test or browser timing has run.

This narrows per-page and per-object allocation while keeping current page budgets and hit behavior. The full window, document and revision ownership work remains separate. [Streaming Find](PDF-FIND-STREAM-1108.md) · [Retained owner design](PDF-FIND-OWNER-SEAM-CANDIDATE.md)
