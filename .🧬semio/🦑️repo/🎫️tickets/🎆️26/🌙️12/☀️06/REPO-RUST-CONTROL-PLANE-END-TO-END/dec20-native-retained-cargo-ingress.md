# Native Retained Cargo Ingress

The native Cargo launcher now consumes the authored `--source-root` option. It requires the separately supplied full expected `--source-digest`. Both values select an existing checkout generation through the native retained ledger for the paired original repository. The native launcher uses the resulting typed source owner for an isolated, locked release `check` or `build`. The current Darwin fallback remains callable through its existing owner. This change contains no fallback application call or new rollout.

The authorized native entry has this shape.

```text
repo --repo <original> cargo --store=isolated --configuration=release \
  --source-root <retained-root> --source-digest <full-expected-digest> \
  -- check --locked --lib --bins --manifest-path <held-manifest>
```

A root alone, digest alone, invalid digest, shared or prototype mode, missing or duplicate explicit manifest, profile/configuration overrides, unsupported Cargo command, unlocked invocation and trailing operand flags are all refused during request admission. The native launcher accepts a caller working from its physical paired original or the exact retained root, with the Cargo child launched from the retained root. It does not import environment pointers as source authority. The held checkout generation determines the actual workspace, the physical manifest, `Cargo.lock`, `.cargo/config.toml`, and `rust-toolchain.toml`. Those files are selected by exact ledger row spelling, read by the anchored workspace descriptor within authored limits, and matched to their expected digests. The Cargo workspace owner of the verified manifest must be the held root. File and ledger identities are checked before lock/registry preparation, before each admitted child, after it exits, and before the existing hold reply can authorize staging. Ledger and file observations honor the caller's cancellation signal.

Retained invocations reject disabled host capacity and require positive paid jobs and memory together with the existing broker and native jobserver before the child can attach. Their unit-cache source is the retained root and offload is pinned to local execution. Ordinary invocations still pass through the original Cargo setup. The selected retained source skips live generated-source production in the existing hooks. A locked request prevents the native lock-preparation hook from refreshing the source lock. The launcher continues through existing isolated scratch, capacity booking, native scheduler, outcome and capture. If capture is requested, its metadata and provenance now use the effective retained child directory. An isolated hold replies with the physical scratch paths while stdin remains open. A future fallback consumer should attest its exact two executables from the capture while that hold is live, stage copies before closing stdin, and sign/publish only after the actual terminal agrees. The existing native single-command launcher still executes one Cargo phase per invocation. A shared admission spanning both typecheck and codegen is a separate owning change before that route can replace fallback.

- [Native route](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:33)
- [Closed paired request and manifest selection](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🦀️.rs:99)
- [Physical retained-source owner](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🦀️.rs:14)
- [Scoped ledger and physical input verification](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪪️retained/🦀️.rs:147)
- [Cancellable phase rechecks](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs:326)
- [Existing native hold consumer](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts:82)

The independent Python argparse and hashlib oracle passed 11 request vectors and seven exact physical-input vectors. Gated rustfmt syntax parsing passed for all eight edited Rust files. Native unit tests use the same JSON inputs, with an added cancellation and post-verification byte-drift assertion. Cargo execution, rustc typechecking, native fixture execution and installation were outside this run's scope.

A scoped managed test attempt for `semio-framework-repo-cargo-request` was refused before Cargo with `stale-binary-contract`. The current public generation recognizes that the live Cargo ingress contract is newer than its own. The attempt ran with automatic repair disabled and did not add an installer or compile. The test needs the new signed generation or another existing owner that expressly supports this contract.
