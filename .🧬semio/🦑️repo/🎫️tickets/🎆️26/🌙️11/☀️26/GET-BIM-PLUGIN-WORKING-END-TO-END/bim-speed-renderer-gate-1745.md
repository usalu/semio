# Speed renderer evidence

The authored editor speed specification excludes SwiftShader frame times. The speed proof now requires a nonempty renderer identity, rejects unavailable or generic identity and recognized SwiftShader, llvmpipe, softpipe, software rasterizer, Microsoft Basic Render and WARP names. It accepts actual reported hardware identities without an exhaustive GPU allowlist. This is classification of the browser-reported WebGL identity, not independent attestation of the physical GPU; unrecognized software names remain a limitation.

Neutral renderer vectors are checked against an independent SQLite predicate. The adversarial proof test demonstrated the previous false pass in `20261230T174356659Z-43484-6mvnzc`. Proof, editor and capsule tests passed in `20261230T174413206Z-44373-9ehr6g`. The following synthetic installer rehearsal in that same run stalled in its subprocess and was cancelled; no synthetic installer pass is claimed for this revision.

The navigation gesture currently records frame intervals but no camera or pixel change witness. Pan and orbit could use untimed before/after reads; zoom reverses direction to its initial view, so a final read can reject a correct gesture and a mid-gesture canvas read contaminates timing. A distinct nonintrusive witness remains needed. The current editor speed profile assigns no opening or schedule threshold; older House opening targets measure a different starting event and cannot be substituted without matching semantics.

The later isolated installer rehearsal `20261230T174738346Z-54348-z8mdqj` passed after making the installer Git check asynchronous and cancellable. It installed 10 of 10 synthetic entries.
