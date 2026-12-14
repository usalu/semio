# Replica last-good closure

The supervisor loads command, resilience, attestation and index-lock code using computed file URLs. Bun's scanner correctly reports only the seven static Node built-ins; this is why the prior last-good seal contained only the supervisor. A separate probe also found that Bun rejects unstripped shebangs and declaration files, previously hidden by the silent catch.

The boot entry now seeds the existing non-test module tree, follows its relative imports using the runtime scanner, strips a shebang for scanning, uses a TSX loader where needed, and does not scan declaration-only files. A scanner failure prevents creating a new last-good seal instead of certifying an incomplete one. Existing fallback without Bun still retains the module tree. The startup/keep digest comparison still fences changes while the child runs.

The injected supervisor fixture dynamically loads a shebang-bearing command which imports a helper outside the module. The red run `20261213T171328230Z-22887-ix529c` showed that the command was absent. The full focused last-good suite passed three tests and ten assertions in `20261213T171450609Z-23861-ejf29x`; the real source scanner probe covered 478 files without an error in `20261213T171351740Z-23160-5i2zr4`.

Changed `🔁️replica/🥾️entry/🟨️.mjs` and `🔁️replica/🥾️entry/🧪️tests/📌️last-good/🟦️.ts`. No boot installation, deployment, daemon restart or running seal modification was performed. The next installed boot must run long enough to make its own new last-good snapshot.
