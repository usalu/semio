# Forms source continuity across proofs

The full-build owner prints FORMS_FULL_BUILD_V1 as a digest of the distribution manifest and files; the publisher copies and verifies these exact output bytes before packing. This is output custody, not an input source-cut attestation.

The native gate validates the exact owner command and successful capture, Cargo provenance receipt digest, two named passing harnesses, and mtimes of a selected source list. It does not compare the build source cut against the native source or verify the entire source closure against the build. Receipts 20261228T063738759Z-71488-hppwxh and 20261228T063758571Z-72573-tienke. Therefore the required two successful owners do not establish an identical source snapshot.

Existing owner APIs withExistingCheckoutSnapshotV1 and withVerifiedCheckoutSnapshotV1 can retain and verify an exact managed source generation for a callback. Existing retained-source overlay use is restricted to BIM React prototype and held-run source cut to the WGPU renderer route; no supported Forms CLI selecting the same finished cut for both owners was found. See failed-cut-retry-custody.md and its source receipts. A shared authenticated owner would need to retain one verified cut across both operations and bind its digest into both attestations. No product edits or builds performed.
