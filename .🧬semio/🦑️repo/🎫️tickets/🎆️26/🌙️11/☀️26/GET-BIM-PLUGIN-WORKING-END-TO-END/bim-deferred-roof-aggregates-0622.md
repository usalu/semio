# BIM Deferred Roof Aggregates

2026-12-13 06:22 UTC

The private receiver donor deferred-roof-aggregates.rs begins at the sealed storey-space frontier, identifies each authored roof type by paid bytewise comparison, checks its exact layer count, and authenticates each ordered layer product against the issued roof ID before passing the retained child vector to SpatialLinkRow. Its public step returns one completed relation ID; its writer-local frontier receipt is available only after all source roofs are sealed. The source interface implementation for ModelSnapshot is in ifc-roof-aggregate-source-impl.rs. The fixture donor is deferred-roof-aggregates-fixture.rs.

The fixture must retain each bay and main roof layer product instead of retiring the preceding product in each loop. Bay products #1965, #1971 and #1977 aggregate under #1959 in #4124; main products #1985, #1991, #1997, #2003 and #2009 aggregate under #1979 in #4125. IfcOpenShell verified the ordered names and tags in both retained IFC4 exports (run 20261213T062204319Z-34040-uwgu34).

Writer donor SHA-256 388be6fc49d611ebc729f14d4d0c2cf7135e2a8848be81bdaa62506660bec66f. The donor and snippets passed rustfmt syntax only; they are not mounted, typechecked or executed. One-item/64-work behavior and independent IFC serialization remain to be tested on an authorized build host.
