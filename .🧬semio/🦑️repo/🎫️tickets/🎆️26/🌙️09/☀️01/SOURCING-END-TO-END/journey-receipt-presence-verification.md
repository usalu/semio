# Journey Receipt and Reverse Presence Verification

The Hub journey now hashes each observed service-worker Wasm response body and compares the digest and actual byte count with the validated bundle manifest, retaining the existing content-length assertion, response eligibility, and observation timeout. The reverse presence step explicitly hovers and waits for the peer hover before clicking and independently waiting for selection.

The language-neutral `journey-core-receipt-cases.json` covers a matching body, a same-length modified body, an incorrect response length, and a truncated body. The Bun receipt test passes all four cases; Python `hashlib` independently confirms their expected outcomes. The reverse-presence test executes the actual journey step with a simulated peer and passes positive, missing-hover, and missing-selection cases. The receipt test initially failed before the verifier was introduced. No browser or build was started.

Global console gating was not changed: the existing runner filters `BAD` patterns and page errors, while recording other console errors. The available journey verdict documentation does not authoritatively classify expected link-cut console noise, so broadening the gate could reject the deliberate link interruption.
