# WC component frontier

After Dining Table override relation #2294, source component ordinal 11 is cmp-wc, with Plumbing family fam-wc. It is hosted by w-g-west, whose source geometry and wall depth yield position (0.185, 7, 0) and yaw -π/2. Its two visible source cuboids are bowl and cistern; the independent source-driven verifier matches all 14 ordered mesh points and 24 faces in both retained IFC captures. verify-wc-component.mjs SHA-256: 9011db0829d6354815b832ddac89f0f094fa30c55a48b04be2e61adab6177677.

The captures show family labels #2295–2297, authoring set #2298, IFCSANITARYTERMINALTYPE #2299, mesh #2300–2301, body and placement #2302–2306, and IFCSANITARYTERMINAL #2307. The following #2308 starts another object family.

Private wc-family-occurrence-delta extends exact inventory f4ac06ac59aede6ff139e9d313de215fe10a24ae5568207cf081e3315583d25f; updates SHA-256 cf91e699ee9fc2bde44260765610a4a1f38c86f92053a438b731302735c0211f. It binds the new distinct Plumbing family to the preceding authenticated furniture override and permits sanitary occurrence output for source-proved Plumbing ordinals. wc-component-fixture-splice.rs SHA-256 2af0cf5ebd9f261cbc90827e6a40cdcf0f6ca219d2721b2d6bc9ce9c069c1422 checks the expected continuation. Rustfmt parsed the candidate; no Rust build or fixture execution was performed.
