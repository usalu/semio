# WGPU Manifest Refresh

The guest changes its UI document when it serves a requested page. The live resource driver resubmits the manifest scan on that revision change, keeps completed pages, and restarts the partial page. Previously the rescan compared the aggregate lane extent and hash and the latest segment descriptor. Earlier segments could disagree with the fresh inspected manifest while that comparison still accepted the retained prefix.

The driver now remembers every accepted resource descriptor in order, within the same fixed bound as its existing lane quote. It checks the entire retained prefix against the fresh manifest under funded work and transfers that record with the verified resource. The remount check verifies complete descriptor count and position before reusing a verified lane. The marker document revision continues to bind each page cursor. The accumulated lane remains available across marker-only document updates when the descriptors agree.

The neutral corpus covers unchanged descriptors, same last segment with a replaced first, reorder, and truncation. All four passed the independent Buffer oracle in `20261212T165641338Z-61151-7xyehl`. The native resource group passed all 15 tests, including the new ordered descriptor regression and retained cursor-to-bank test, in `20261212T165637803Z-60982-3ft3hw`.

The live renderer still receives a String carrier. The next conversion needs to carry the paged bank through verified admission and retain the prior displayed pair until both typed lanes are ready. The current native result verifies resource acquisition and retirement boundaries. It does not cover publication of typed resources by the renderer.
