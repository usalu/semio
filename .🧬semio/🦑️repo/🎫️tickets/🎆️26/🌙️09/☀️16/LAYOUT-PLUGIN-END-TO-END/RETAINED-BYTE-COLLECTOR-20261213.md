# Retained Export Byte Collector

The app's existing `LayoutExportToolJob` retained-wire decoder now uses a reusable app-owned byte collector. It retains the admitted byte backing and declared extent, checks consecutive page offsets, binds an in-progress page to its exact borrowed allocation and extent, and charges bounded copy fuel and bookkeeping before extending the vector. The existing job still retires that vector in its original close lane. Its prior wire-page owner test was updated; a neutral fixture and Rust test cover partial pages, wrong offsets and a substituted page with identical bytes.

This is exercised by the existing retained-wire job path. The current `LayoutOriginalExportWork` Original-image candidate is not yet handed to this collector: its scoped read session still lacks an exact broker-correlated cleanup receipt for an unknown initial owner, and starting it would create an unretirable path. The collector does not establish authentication or verify a digest; those remain the session/Store owner's responsibilities before decoder admission.

A SQLite oracle checked six fixture transitions. Rustfmt parsed the changed files; check mode reports existing-style differences. The Rust owner test and end-to-end export were not run because the dependency image is absent, so type correctness and the mounted scheduler path remain unverified.
