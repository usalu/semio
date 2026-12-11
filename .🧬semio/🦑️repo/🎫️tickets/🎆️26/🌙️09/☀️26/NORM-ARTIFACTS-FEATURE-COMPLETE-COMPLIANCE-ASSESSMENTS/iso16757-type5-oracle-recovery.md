# ISO 16757 Type 5 oracle addressing recovery

The shared independent mutation oracle previously guessed the `newEvidence` target recursively and overwrote the product preferred name. It now resolves the identified product and, when supplied, a variant owned by that product, writes only its `type5`, checks geometry and recognition provenance against the same typed production contract, and computes the inverse from that exact owner. The committed neutral product fixture, plus a two-variant isolation/inverse witness and missing-target, invalid-geometry and invalid-timestamp cases, passed.

The current full-family independent audit ran 5,845 handlers over 15 families: ISO 70/70, EN1997 432/432 and DIN18599 159/159 passed. One EN1993 duplicate-insertion fixture failed and is independently owned. The full audit excludes identity/carrier checks and is an oracle execution, not a native production build.
