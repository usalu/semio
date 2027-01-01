# Bounded reuse of textured IFC Type previews

The Type viewport only reused meshes when the entire model omitted texture maps. R406 reuses a complete small pixel texture with its Type mesh while the open model, exact source, edit identity, type and texture-map state all match. It retains a single Type preview per model. The cache uses the existing 16,000-value geometry budget and a 1 MiB grant for canvas pixels and retained texture corners. Mixed-atlas layers, failed texture composition and unsupported transforms remain outside the retention budget.

Native coverage exercises the precise grant boundary, multiple textures, oversized textures, unsupported transforms and mixed-atlas exclusion. Three native tests and 18 assertions passed in `20270101T095254296Z-66287-gd8qww`. Strict TypeScript passed in `20270101T095254293Z-66285-ilss6n`. The real browser journey checks whether the return-to-model control becomes available within the same click event on a repeated open, compares the actual canvas, and verifies that a later native edit triggers new evaluation and exact STEP export.

Two ordinary builds authenticated 10 assets totaling 7,078,050 bytes. Plan `79db530eefa947a9a71307389a314ff893f0eead90100c9b84cd9d9baacfd8f9`. Package `d79d91828cb84a23941b1dcec6b213ce9c10ce0a5460f90ef92aea16414b4611`. Authentication `20270101T095314935Z-71566-cpeomr`.

The baseline Chromium probe confirmed that the second open still took the asynchronous path in `20270101T095133217Z-43269-k8m6at`. Exact R406 native validation over installed R405 passed 62 cases and 220 assertions in `20270101T101443523Z-18159-6tpq1j`. Candidate qualification `20270101T101430242Z-13241-3aoues`.

Exact qualification passed 93 cases and 464 assertions in native, Chromium and WebKit. Both browser engines verified synchronous cache reuse and invalidation after editing. The publisher built from installed ordinary source and staged R406. Independent physical byte verification passed in `20270101T102837511Z-27643-syf6b2`. Four installed Chromium cases and 43 assertions passed in the completed publication `20270101T102754269Z-87396-dhpd2o`.
