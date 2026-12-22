# Old emitter on f23 retained cut

The a2df pinned group compilation receipt records successful Cargo cwd /Users/ueli/.l/3f08/c/dbbba4dc02b5 and its manifest below that root. The current f23dd7c8314c retained directory is a different root. verifyPreparedDescriptorEmitterV1 requires the prepared cut proof, same checkout and prototype/platform pin, matching actual tool and compilation, and both compilation origin workspace/cwd/manifest and receipt cwd/manifest equal to the exact held source root; it then checks observed source and Cargo inputs and rechecks custody. The old pin therefore fails the exact origin check for f23 even if all relevant bytes match. Parser admission is not verifier acceptance.

Pinned BIM first performs a reuse-only retained preparation and falls back once to full preparation if no reusable completion, as described in pinned-launch-two-preparations-2152.md. The safe read-only probe here was reading the actual receipt cwd/status and confirming the distinct retained root; the production verifier needs an issued prepared proof and held stores, so it was not invoked independently. No launch, source or artifact was changed.

## Publication indicators

Prepared-browser buildPreparedDescriptorEmitterV1 compiles under the held cut, derives binary, receipt and index digests, verifies observed inputs, and publishes the immutable productsRoot/ep/<platform>/<key> group. The key hashes the JSON array of version, prototype mode, platform and three digests. It then reopens and rechecks the exact tool before returning the pin. A Rust link or staged capture line alone does not establish this publication.

Ordinary buildDescriptorEmitterV1 instead publishes the standard productsRoot/browser/<mode>/tools/<namespace>/<platform> artifact; a native descriptor build does not by itself establish an ep pin. Inspect the actual group and successful compilation receipt cwd against the f23 held root and use its actual three digests only after the owner has completed.
