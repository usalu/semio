# Worker routing during Original admission

The q4 actor owner reserves an opening before awaiting Original admission. The reservation previously did not keep the worker target current when the actor moved to an exclusive shard, released its exclusive route, or acquired a replacement worker at the same shard index.

Run `20261229T181223893Z-60192-arvyiv` exercised the real routing and activation methods on the marked q4 bytes. Three cases posted to the wrong worker. An unavailable worker refused the message in the transport.

The q7 candidate revalidates the current route and exact slot immediately before constructing the activation and posting. If the route changes or the worker becomes unavailable, the host uses the paid unposted return. Route cleanup is scoped to the original slot, preserving a new route even if it reuses the shard index. A requested disposal removes the actor from the current slot while a pending Original is returned by its owner.

The compact stage `q7` contains 16 exact writes. Its manifest SHA-256 is `450b283c64baee5db7acef8202ffe9ab01955b7f4f0a98396c753bf4663f4ab5`. It retains the q4 predecessor bases, adds two authored test assets, and runs the new tests through the regular concurrent-activation suite. Repo run `20261229T181521243Z-67919-exw18h` passed 19 tests with 94 Bun expectations plus the new tests’ strict and SQLite assertions. The native continuation was updated to require q7 in `20261229T181551842Z-69151-9vmd37`.

The mapped tests include simulated worker and transport outcomes and real routing, activation and funded stock owners. Full typechecking, the mounted real browser guest, and the managed q7 landing are pending.
