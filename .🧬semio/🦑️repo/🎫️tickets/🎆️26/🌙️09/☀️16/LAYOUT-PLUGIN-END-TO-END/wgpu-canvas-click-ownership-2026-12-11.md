# WGPU Canvas Click Ownership and Layout Drawing Checks

Two Canvas document drags reaching the same coordinates within the double-click interval previously qualified as a double-click. The shared WGPU scene keeps the matched press origin and a sticky movement flag. A drag clears click pairing, even when it returns to its origin. The release includes the final coordinates in that classification. A valid pair keeps its double-click behavior.

The shell checks the exact admitted window kind before sending an optional `canvasDoubleClick` to a guest. An action declared by a sibling window does not admit it. This matches the ownership rule used by React. WGPU still publishes the ordinary pointer-up independently. The scope check runs after resolving the canonical invocation and before calling the guest.

- The pinned Rust compiler and JavaScript evaluator passed the five shared travel cases, including movement observed on release and movement back to the origin (`20261211T012504701Z-33042-5yz3h8`).
- The exact-source shell ownership check failed before the new guard (`20261211T012310998Z-24939-xj2fz2`) and passed after it (`20261211T012457441Z-32937-4m1fnc`).
- The WGPU renderer Rust suite now includes two successive drags with a shared endpoint. It checks the complete down/move/up publication and the absence of click pairing after each release. The repository build has not run this test. The changed Rust files parsed with the pinned formatter.

The Blueprint readiness smoke now selects the exact page through that window's published accessibility controls before checking tool activation. The additional Drawing child smoke checks that the Inspector addresses the same page, then creates the child and waits for the page's Clear control. The synthetic accessibility readback tests passed. Current renderer and Layout publications are required to run either smoke. The child smoke does not cover held-pointer gesture retirement.

Current-source mounted React, WGPU, and signed Hub verification remains pending. The local native build admission snapshot at `2026-12-11T01:24:48Z` reported 3,203,657,728 physical bytes free against the enforced 14,495,514,624-byte floor, while the managed collector was running.
