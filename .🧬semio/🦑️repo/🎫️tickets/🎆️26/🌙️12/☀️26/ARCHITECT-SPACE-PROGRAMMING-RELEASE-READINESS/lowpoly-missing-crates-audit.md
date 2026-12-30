# Lowpoly missing crate sources

Live scan `20261227T084405414Z-23764-lfqhsm` found five missing Cargo manifests: commands media, paint and dispatch, and mutations groups and paint-content. Authenticated m11 read receipt `20261227T084438074Z-24836-ur3mg3` contains all five exact manifests and their corresponding `[lib] ../../🦀️.rs` sources. Manifest SHA prefixes in that order are `876b98ef`, `87d0e599`, `ccfc1eb0`, `b936bb7d`, `fc294885`; corresponding source SHA prefixes are `123569fb`, `caa53bf2`, `11437446`, `071443a1`, `e721c3d6`. The full digests and source bytes are in the receipt. M20 lacks the dispatch manifest. M11 dispatch package listing contains only Cargo.toml, with source at the referenced parent owner.

The 23 direct `#[path]` source companions referenced by the five peer root files exist live, as checked in `20261227T084505608Z-25705-5fmll4`. Existence does not prove semantic compatibility or transitive completeness. The coordinating owner handles restoration; no production files were modified here.

## Live workspace recovery

The native direct descriptor source cut `0338d896189e` preserved the previous Hub lock after offline settlement reached the absent Lowpoly command dispatch manifest. A separate workspace-member path scan found five exact missing manifests among 4,647 local manifest references (`20261227T084405414Z-23764-lfqhsm`), outside Architect's normal source-module traversal.

The complete authored g1-m11 peer read `20261227T084438074Z-24836-ur3mg3` supplies all five manifests and their matching library roots. The manifest-to-library contracts and exact byte hashes were checked before writing. Two library roots already had identical bytes, three library roots were created first and the five manifests followed in `20261227T084545192Z-26913-p40yh6`. The current workspace-wide scan then reported zero missing manifest paths (`20261227T084551326Z-27152-jau469`). The 23 companion source paths were separately checked. No held source cut was modified. Current native compilation and the Hub lock's next managed settlement are independent of this live path verification.
