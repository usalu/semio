# Split-cut browser wire guard

`browser-site/🏗️run/🟦️.ts:100–113` invokes missing `assertFrozenBrowserWireV1(component, frontend, signal)` only when component and frontend source digests differ; `browser-site/🟦️.ts` invokes it in the corresponding inspection path. The adjacent playground-selection comparison is separate and cannot establish wire compatibility. Existing frontend tests exercise the frozen overlay, not this contract. A scoped product-source search and retained cuts `6d20c4ea3c82`, `b331755b1daf`, and `b71578e054d6` did not recover its implementation. The claim service returned no holder but reported 10,151 pending stale claims, so ownership is unconfirmed.

The full authoritative wire file roster and comparison semantics have not been established. Creating an empty module, unconditional success, or a guessed subset would weaken the split-cut check. No source or tests were changed.
