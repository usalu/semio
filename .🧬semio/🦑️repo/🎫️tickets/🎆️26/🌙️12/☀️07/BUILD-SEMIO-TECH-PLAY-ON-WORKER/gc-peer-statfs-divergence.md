# GC peer statfs divergence

The current live collector and visible `source-bf30dda1` lane both have SHA-256 `863d71db647f3c1bfd5ed6c47ffe97973fd7b7ff61c33ea7b4c25d644928d3e4`. The tested reconciliation `77b31ec1f4da0078316f473c7d4966e12d7e1257544cc0d074ec3d09d7135efb` remains as exact bytes under `.cache/f/lost/1797198166223-000000-g1-server/<original command path>`.

The peer content adds the owned `nativeStatfsSyncV1` import and uses it instead of Node `statfsSync` in the host-pressure calculation. Its implementation is the repository's platform-aware statfs boundary, including partition and Windows cases. This is independent new functionality to preserve.

The same current content omits all three tested changes: it selects whole Rust for background temporary areas, calls the full post-collection tool verifier, and runs both global orphan sweeps for explicit areas. The existing test owner still imports `collectGlobalOrphansV1`, which current source no longer exports. The prior focused proofs and known base/archive provenance are in `scoped-gc-reconciliation.md`.

A later reconciliation should apply only the previously verified scope and verification hunks onto a freshly reread current file, retaining the native statfs import and call, then rerun the three focused suites. A blanket restoration of `77b31e` would discard the peer's statfs change. This audit changed no production source and ran no collector or build.


## Reconciliation after capture

The exact peer preimage `863d71db647f3c1bfd5ed6c47ffe97973fd7b7ff61c33ea7b4c25d644928d3e4` was reread, and the independently retained tested `77b31e` scope changes were combined with the peer's platform statfs import and call. The final owner was reread after verification as SHA-256 `137b2bf48d3d68f55dd384c3c2cea0cbd2b136a2a4624ea6f70764c8e53cb53f`. The exact peer-to-merged patch is `prepared-gc-statfs-scope.patch`, SHA-256 `00d44ff58b5c42e39fb67f06bfd15fd9d60eb4b8317df3529fc8dcb08ac1ed7d`; its peer preimage was independently reconstructed and hash-checked.

The background test was red before restoration in `20261213T214626140Z-92157-whsab5`. The initial merge accidentally omitted a `const` in the peer statfs expression; the first three test loads failed on that syntax, it was corrected immediately, and the patch was regenerated from the verified original peer bytes. Final tool-pins suite passed 14 tests and 75 assertions in `20261213T214751675Z-93670-yap4bc`; orphan-scope test passed three assertions in `20261213T214751675Z-93668-dtzqjp`; Rust temporary scope passed 16 assertions in `20261213T214751675Z-93669-ke46u5`. No real collector, promotion, build, image or process action was performed.
