# Peer recovery for omitted source files

Release 476 published its descriptor at 17:56 UTC. The Wasm source closure then refused the missing composite solid module. A scan of 13,508 explicit Rust module declarations found the same missing body and the IFC name-parts module. Repo’s mesh returned identical bytes from g1-m14 and g1-server. IFC was also present on g1-m10.

- Composite solid module, 9,109 bytes, SHA-256 `0506fdd25494113ac965f4cb91a3930dd5a16849aabfc7891bd03d1f7d9a167f`.
- IFC name-parts module, 11,766 bytes, SHA-256 `3f23c59841100fd96baa96384698e3933a7acf63e02bf0321a24d48cc1738178`.
- IFC name-parts fixture, 904 bytes, SHA-256 `ac48560fe702a996f82fa799a02f53f1e9ccd793090fa42859e211b2b4470868`.

The restoration verified incoming and local bytes and created absent canonical files. The explicit-module scan then reported no omissions across the scoped trees. A separate static-include scan provides fixture leads. An initial two-peer check of 31 additional unresolved fixture references found no matching bytes to restore.

Release 478 captured the first recovery at /Users/ueli/.l/3f08/c/8ed9a14274ce with digest `8ed9a14274ce19147a88bcf473c850a0b836ab28e6154a9057078ce6809df470`. It includes the composite implementation and predates the preview flattening, staging and component reference remap sources and public wiring. A new snapshot is required after these recovered mesh modules are reconciled.
