# Exact PDF index custody

The page index previously reused a thread-local entry keyed by an eight-byte publication revision and layout. Editor and reader jobs now supply the admitted app instance, parent document and complete canonical base revision. Committed renders use the corresponding authority from ArtifactView. Preview and other unbound reads use a temporary index and leave the live retained entry alone. Layers and page layout are still required to match. The PDF 1.4 host supplies its original document authority when it lifts pages for the shared renderer.

A separate accessor borrows matching search results without starting a scan. The authored native fixtures cover matching and nonmatching queries, unchanged work counters on borrowed reads, different full revisions with equal prefixes, different parent documents, different app instances, and preview reads. Independent SQLite controls pass all five custody cases. [Independent case model](FIND-INDEX-CUSTODY-ORACLE.md)

This makes cache reuse source-specific. It does not by itself bind a click to a previously displayed result. The ordinary render still completes a search on a cold miss where an index has no matching retained scan. A fresh build is needed for full native and browser qualification. [Committed render path](FIND-COMMITTED-RENDER-TARGET.md)
