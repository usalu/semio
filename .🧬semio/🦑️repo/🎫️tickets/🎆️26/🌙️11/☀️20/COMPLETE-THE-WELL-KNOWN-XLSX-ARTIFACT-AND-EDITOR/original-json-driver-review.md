# Original JSON driver source review

Read-only review of the staged `native-json/separate/owned-scanners/original-json-driver.rs` and contemporaneous staged scanner and stack signatures; no Cargo or edits to source.

The call signatures in the reviewed source align: `progress` accepts scanner outcomes with `ValueError`, `scanned` accepts `JsonSpanFailure`, and stack suspend/resume/release return `RetainedCloneStep`. Moved leads and spans retain only the source lifetime, so the issued span can outlive closing its producer. This is a source review rather than compilation.

The lead scanner is retired after its paid one-shot handoff. Container acceptance first checks authentic source pointer, original source turn, exact expected start, kind and phase. A parent is suspended before opening nested objects or arrays; a completed nested span survives funded closing of the child and is delivered after LIFO resume. A scalar or key is closed after the parent advances. Root completion requires the root object trailing EOF; nested strings and containers validate boundaries before issuing their proof.

Cancellation prioritizes the lexical children, detached token and scanner, completed span, active frame, suspended parents and finally empty pages. The issuer check happens at every public turn. The stack guard requires funded release; a caller must drive `close` to `Complete`, including after errors and depth-limit refusal, rather than dropping the owner. Frame stack reports pending without losing active custody. Receipt helpers discard state tags but preserve the attached progress; terminal statuses that need action are separately handled for string and finite number.

No definite signature or state-machine defect was established in this source-only pass. The executable fixture should cover nested object and array values with whitespace, malformed string and non-finite numeric boundary, insufficient-grant yields at every ownership transfer, and cancellation at each intermediate suspension, including an allocated empty stack page.
