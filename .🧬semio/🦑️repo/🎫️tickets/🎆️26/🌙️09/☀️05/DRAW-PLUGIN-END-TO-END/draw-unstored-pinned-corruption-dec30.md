# Unstored recovery with damaged pinned images

The previous partial-file recovery covered missing blobs and blob ports that return damaged bytes. The real blob store instead throws a hash-mismatch fault when a pinned blob is damaged, so unstored Save failed before the partial-file warning could be delivered. A real blob store using the IndexedDB test double reproduced the fault (red 20261230T063842626Z-31745-7uh4lk).

When a caller explicitly permits missing images and does not require source-holder custody, the image scope now reports that exact hash-mismatch fault as missing; it omits that image from the temporary file. Unrelated read errors and strict recovery continue to propagate. The focused real blob-store and image custody suites passed 12/12, 44 assertions (20261230T063908103Z-65333-4nw9gn).

The existing mounted shell/picker fixture was extended to corrupt an actual pinned blob. Its current run did not reach collection: shared React drawing host imports a missing ./✂️section/📐️analytic/🟦️.ts module (20261230T063925441Z-87975-skfgwt). The prior missing-blob mounted run passed, but the new corrupt-pinned mounted case remains unverified. No live browser test was run.

## Mounted follow-up

The mounted fixture's newly generated corrupt and good image hashes were not in the sorted order required by the real current-byte receipt decoder. Consequently its reference read was refused and its fallback omitted both test images. The fixture now emits a canonical sorted receipt. With the real shell, real blob store, controlled file picker and IndexedDB test double, the completed file contains the good image, omits the damaged pinned image, and emits the existing partial-file warning only after the picker closes. The focused mounted case passed 1/1 in 20261230T064831881Z-22251-vtz6fo.

The ticket-only configuration replaces an unrelated missing analytic-section module with a throwing fence; this test did not use that section. It is not a live-browser or native-runtime test.
