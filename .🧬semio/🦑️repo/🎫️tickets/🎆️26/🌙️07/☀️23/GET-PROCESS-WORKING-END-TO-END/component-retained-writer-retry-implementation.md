# Component retained-writer admission retry

The Cargo pass now returns an authenticated, WeakMap-branded admission-only wait as settled continuation data before leaving issued input and compute operations. The exact same writer can retry after the previous compute and per-attempt continuation state drain. A fresh driver state and stable input environment are created for each attempt; the scheduler, Cargo build leases, and configuration prelude remain outside the writer. Non-settled exceptions, including an escaped typed exception, exit and release the writer with their original failure. The writer retry owner uses the existing typed evidence, cancellation check and backoff.

Inside the writer the Cargo input path borrows only previously adopted selection and roster views, rechecks them, and requires exact authenticated workspace writer custody with the original storage control. An unadopted selection is refused instead of fetching or acquiring lower-ranked configuration custody there. The grouped factory completion is skipped for an admission-wait continuation and continues normally for successful work. Disk headroom admission and global Warden policy are unchanged.

Validation:
- Real Native image: a first attempt wrote below its workspace headroom while preserving the original writer, then a settled retry completed; invalid owner and cancelled controls, forged values, ordinary errors, cancellation, and accepted image cleanup were tested: 20261220T093708204Z-26653-fhjpa7 (11 assertions).
- Real component driver with the production writer-retry owner, a test-supplied authenticated writer/compute callback and a fake Cargo pass: two attempts and one writer, then successful staging: 20261220T093835153Z-30229-q52xzg (8 assertions). This does not execute the complete production driver-stages closure or its real Cargo input acquisition.
- Settled-only classification and escaped failure/cancellation tests: 20261220T093904443Z-31660-aractp (19 assertions). This was red before unsettled typed errors were distinguished: 20261220T093613898Z-24163-sqf1xk.
- Exact adopted selection and all-or-nothing roster tests: 20261220T093527168Z-22453-do8t1s (9 assertions); settled/typed admission fixture suite 20261220T093346172Z-18206-a245h3 (12 tests); scheduler-cut 20261220T093757375Z-28826-lvrep8 (2 tests).
- Source limit checks passed for the component driver, driver-stages, and Cargo inputs; fleet peak records were unavailable for two checks.
- The broader Cargo dependency suite has two unrelated existing failures in its Wasm recovery expectation and an AST fixture missing repositoryCargoManifestArgumentsV1 injection (20 pass / 2 fail, 20261220T093124745Z-12236-xka2ka).

No full native compiler or Process playground run was started. Complete production driver-stages behavior, actual adopted Cargo inputs under the physical writer and a fresh playground remain unverified; the integrated driver test supplies real custody but its own capacity callback.

Changed paths:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔁️settled-wait/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🔁️settled-wait/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🔁️settled-wait/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/♻️admission-retry/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/♻️admission-retry/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎭️stub/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🪢️writer-retry/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🪢️writer-retry/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🪢️writer-retry/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/🪢️adopted-only/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/🪢️adopted-only/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/♻️settled-retry/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/♻️settled-retry/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🦀️cargo/🟦️.ts`


## Follow-up validation and fixture corrections

The production driver-stages input-port declaration was exercised directly in a lightweight TypeScript seam test with a language-neutral four-case fixture and independent SQLite trace. Cold input uses cold admission; an active writer selects adopted inputs and the borrow; foreign storage and offline resolution are refused rather than falling back. Run `20261220T094326982Z-40322-eurmj0` passed 1 test / 6 assertions. This dispatch test uses modeled callbacks and does not replace the Native custody test or prove full live Cargo integration.

The Cargo dependencies suite was rerun after fixing two stale test fixtures: the nested pass AST fixture now provides the current manifest-argument port, while the Wasm retry fixture uses the actual generic ENOSPC relief owner and checks lane retirement, positive versus zero relief, foreign errors and cleanup errors. The capped case now expects one unsuccessful relief, consistent with the production floor policy. Run `20261220T094240608Z-38936-51jrdo` passed 22 tests / 348 assertions; baseline `20261220T093124745Z-12236-xka2ka` had 20 pass / 2 fail. No production Wasm behavior changed.

Additional changed paths:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/adopted-writer.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/adopted-writer.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/wasm-recovery.json`


## Enclosing retry guard

An escaped typed admission exception would otherwise reach an enclosing existing artifact retry after the writer had already failed. The retry owner now marks only that exact escaped error identity as unsettled before rethrowing it; the existing typed predicate refuses that identity and any cause chain reaching it. The original error remains unchanged for diagnostics, while ordinary compiler, Warden, ENOSPC and cancellation errors retain their identity and normal release path. The before test failed `20261220T094417181Z-41780-d6f95b`; the after test passes `20261220T094505303Z-43655-u066em` (2 tests / 21 assertions), including an enclosing cause chain. This adds the exact source path `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` to the changed inventory above.
