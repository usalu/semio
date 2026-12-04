# Native dependency ready frontier

The positive `repo dependencies ensure` path now checks physical membership stamps in Rust when the existing dependency Store reader already holds a sealed receipt and the frontier requires a walk. The worker verifies the content-addressed evidence before using its observations. It returns unsettled rows and the immediate child relevance flags needed for directory relists. The existing Store reader still holds the lease and performs relists, manifest checks, provider identity checks and generation acceptance. Journal and cursor witnesses keep their existing routes. Small frontiers, Windows and launchers that did not advertise the new worker use the retained verification path.

## Physical evidence

The read-only checkout replay checked the genuine 31,912,588-byte ready frontier. The independent Python POSIX stat oracle and Rust agreed on all 104,466 observations and selected 998 rows. The reply used 668,864 bytes. The neutral fixture also checked a new candidate subtree, a missing irrelevant subtree, already-verified manifest text, symlink replacement and corrupted sealed bytes.

Seven interleaved release-mode worker samples used the same receipt and matched the reference reply bytes for every pair. The Bun reference took a median of 428.706 ms (398.976–905.824 ms). The Rust worker took a median of 349.041 ms (329.486–2,343.739 ms). The first native sample was the 2,343.739 ms outlier. These timings cover frontier filtering, including process startup and reply transport. A separately built integrated debug frontend replayed the same receipt in 4.141 s and matched the independent oracle.

## Public verification

The integrated debug frontend with SHA-256 `14ca2a8684397d939b877da969a0639526bd5778a9a700f360cb1a3fbb64aa51` passed all 15 assertions through ordinary issued `repo dependencies ensure` in a private directory-partition Store. It provisioned the pinned dependencies and published the initial ready generation in 17.703 s. The next invocation reused the generation in 6.711 s and recorded zero unsettled rows out of 9,098. Adding `frontier/0/0/package.json` selected one unsettled row and caused the old receipt to be rejected with `membership-changed` in 5.409 s. Five independently interrupted real worker invocations returned 130 with empty output. Scoped TypeScript typechecking passed.

The managed release `3c2764e7bafe06a8e9d72cc31733a27cb9420f6f240011969c2c4cc6d9713b80` passed the same 15 public assertions with the authored journal switch `SEMIO_REPO_CHANGES=off`, forcing the physical walk in the private fixture. Cold provisioning took 13.394 s, warm reuse 3.921 s and late-member refusal 2.680 s. With the journal enabled, the release legitimately selected `cursor` on warm reuse. That run completed successfully without launching the native frontier.

The remaining public latency includes Source capture and materialization, Store lease admission and the other dependency receipts. The public workflow still uses its existing Store and package provisioning owners.

The follow-up Linux source uses the distinct no-follow flag for ARM64 and x86-64, verified against the pinned GNU and musl target definitions. The public candidate above used macOS. No native Windows or Linux public result is claimed.

## Reproduction

- `verify-dependency-frontier.py` compares the actual compiled worker with Python POSIX observations against neutral fixtures and an optional existing checkout receipt.
- `benchmark-dependency-frontier.ts` interleaves the native executable and Bun stat reference for the same sealed frontier.
- `verify-dependency-ownership.ts` runs the public cold, warm and late-member fixture with `SEMIO_PROOF_PUBLIC_DEPENDENCY=ensure-frontier`.
