# Restock Handoff Browser Journey

The operations journey now adds an English and German handoff cancellation case in its own browser context. Playwright rewrites exactly one archive-transfer module and one host-effect module in that context only. The first records the actual attributed effect token and pauses the genuine archive driver after a real pending/running response has been forwarded to its progress callback; the other records the driver's acknowledged terminal. The test matches the visible Cancel ID to the original token's operation, activates it with Enter, waits for the real abort signal, releases the continuation in a finally-protected gate, and requires the archive terminal to be cancelled. It compares exported document bytes before and after, then runs another Restock to completion. The normal operations cases use their original unmodified context. No admission, producer, status or terminal is fabricated.

## Focused check

`repo tools exec --light bun -- <ticket>/journey-archive-gate-test.ts` passed. It checks refusal of missing or duplicate seams, parses rewritten fixtures using JavaScript's parser and TypeScript's independent parser, and checks TypeScript-transpiled current source for both seams. It does not execute the browser journey or prove the deployed Vite output matches the source transform.

## Limits

The bilingual browser journey has not been run: the coordinated React build owner is active and no heavy launch was authorized. The test fails closed if the served modules are bundled, renamed, transformed differently, absent or loaded more than once, or if the archive never reports a nonterminal status. The exported archive byte comparison assumes repeated exports of an unchanged document are deterministic; this needs an actual browser run. The two instrumented module responses are test-only altered bytes and are not qualification of an uninstrumented browser. The gate requires a single isolated active attributed archive load; it does not prove interleaved operations, Wgpu, late cancellation, or cancellation between producer handoff and effect delivery. The cancellation result is taken from the archive driver's acknowledged terminal, not producer completion.

## Browser response regression

The original Playwright response rewrite retained the source response's compressed content length and encoding. Chromium observed the original length (199 bytes) for a 410-byte replacement body. The corrected route intercepts only the two unbundled module URLs and discards representation headers whose values describe the original bytes. Chromium then observed the replacement byte count, saw no stale encoding or validator, and executed the rewritten test module. The local fixture uses a real gzipped HTTP response and a percent-encoded Vite-style path. Both actual source seams also survived the installed Vite/esbuild transform. Neither check mounts Sourcing or produces a real bilingual cancellation verdict.
