# Reviewed ql browser source contract

ql descriptor SHA-256 `f7a2a096061d8140e8012428df86a8b678486bc9b06e707af3d6330ddcd6d092`, patch SHA-256 `05d9ce21f5ae8dd9173058c0d9d0eefee4846c4ce5e1182c561835782e878315`. Relative to qi it changes five postimages: the IFC exporter and its test, wall-layout and its test, and joins. The path roster and two pinned House inputs are unchanged, so the existing runtime/test classifications and geometry inputs apply.

The added focused test first failed without ql in `20261211T023355593Z-86608-rtx79n`; stage binding, successor and acceptance tests then passed 31 tests and 76 expectations in `20261211T023410079Z-86842-m31toi`. The test verifies descriptor and patch hashes, 28 classes, 18 runtime inputs, and rejects changed or unclassified source. These checks do not establish a held ql source cut, compiler provenance or actual browser acceptance. No build or publication was run.
