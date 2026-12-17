# Descriptor Emitter Shortcut Audit

No verified reusable emitter was found for source cut `714d0479ffde72221c11a6a19beb5cc738ff302ac00c87e8b79197d66e442e29`. The live request schema permits `sourceCut` with `publishedEmitter` only for generation3d, raster, stdio-xlsx, or retained CAD; PDF 1.7 is excluded. The normal PDF prepared emitter producer remains the supported path.

The managed pinned-emitter path is `<products>/ep/<platform>/<pin-key>`, where the key derives from mode, platform, binary, receipt and index digests. The currently mounted product root `.cache/b/p/m` has no `ep` directory. The old ticket candidate `.cache/b/p/m/ep/darwin/97041934eacedc9d00939538000d33c63002d352e849c3750fce3a4f0d02b5f8` is absent and was attributed to cut `83646668d272…`, not the current cut. The current cut product root contains the three renderer packages, with no component model or emitter there at inspection.

`verifyPreparedDescriptorEmitterV1` requires the issued prepared selection and resource control, matching pin digests, compilation receipt origin workspace/cwd/manifest equal to the exact held cut, successful Cargo provenance and nonstale captured source and Cargo inputs. An old binary or a locally reconstructed fingerprint cannot establish that proof. No build, copy, publication, stop, or code change was performed.
