# Native Growth Contract Refusal

In run `20261209T030757092Z-60146-721w9d`, 94 dynamic job-pool attempts logged exit 2 with the worker's preceding capacity-contract refusal. The native worker's `checkout::of(root)` refuses if its compiled ledger schema contract and selected checkout's host-capacity schema disagree, the checkout policy is absent or incompatible, or the policy fails admission. The captured log proves this refusal class, not which individual contract predicate failed. It occurs before the ledger recognition check, gate creation or supplemental reservation. The separate per-unit growth path later admitted 826 MB successfully; these repeated failures are not evidence of ordinary low-memory waits.

The separate growth-worker protocol schema now assigns a dedicated exit code to that pre-admission growth-worker refusal. The native worker uses it only when two identical bounded reads yield parseable, incompatible schema or policy documents; missing, unreadable, changing, oversized, or unparseable documents keep the existing retryable exit 2. It reserves the dedicated code against downstream outcomes and retains the bilingual diagnostic. The TypeScript client reports a typed contract mismatch and the dynamic job-pool controller stops attempting extra workers; if previous extra jobs were booked, it removes their tokens and releases their bookings first. The enclosing grant and ordinary timeout, cancellation, unknown worker errors, and per-unit growth logic remain unchanged. The controller does not resume within the same pool if a checkout is subsequently repaired; a new build recreates it.

Test-first runs `20261209T035235040Z-30799-47urv8` and `20261209T035401462Z-31942-aiq7vv` failed before the typed handling and prior-booking retirement respectively. Final lightweight run `20261209T035631842Z-34756-zq8jxe` passed 27 tests and 144 assertions, including a language-neutral exit fixture checked with SQLite, fake worker exits, pressure retry, prior-booking retirement, and source-order checks. Rust tests were added for the shared exit fixture and stable incompatible versus missing contracts but were not compiled or run. No native build, real worker, ledger mutation or change to the active launch was performed.

The native worker code must be built and the exact new launcher selected and verified before it can emit the typed exit; the currently running old launcher still emits exit 2 and its existing controller cannot receive this new classification. A native Rust growth client elsewhere continues to treat unknown worker exits as retryable; this change addresses the observed TypeScript job-pool loop and does not claim that separate client is changed.

Changed files:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🧪️tests/🟦️.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🧪️tests/contract-exit.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🌱️growth/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🌱️growth/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📜️contract/🦀️.rs`


## Source-admission integration

The first sealed-status split capture `/Users/ueli/.lv/o/3f08/c/a21e574b455d` failed at 262,574 bytes against 262,144. The initial local edit would have removed only 183 bytes from that captured set, insufficient. The stable bounded document comparison now belongs to the existing direct capacity-run-admission dependency; the command retains its capacity-specific comparison and refusal. Existing inline capacity-contract tests moved mechanically to `📜️contract/🧪️tests/🦀️.rs` behind `cfg(test)`, with the fixture's relative include adjusted; byte-for-byte normalized comparison of the original tests passed (run `20261209T040043053Z-42227-8yhzyz`). Additional Rust tests cover the stable-read helper. They have not been compiled.

The actual `readRustSourceClosureV1` reader, using the same macOS aarch64 cfg for both roots, measured the failed cut at exactly 21 files and 262,574 bytes, matching admission, and the current tree at 17 files and 195,006 bytes (run `20261209T040020722Z-41856-782pxa`). The 67,138-byte margin also reflects a concurrent peer disk-admission split; this task did not modify those files. Current tree measurement is not a native build or proof a later captured source cut passes admission. The latest TS tests passed 27/27 and 144 assertions (run `20261209T040035162Z-42103-7vd4pv`); no full build or Rust test was started.

Additional files: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs`, its `🧪️tests/🦀️.rs`, and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📜️contract/🧪️tests/🦀️.rs`.


## Growth protocol isolation

The native checkout capacity fingerprint projects the `x-contract` pointers of `host-capacity/🧬️schema/🔣️.json`; it does not read `🎫️gate/🧬️schema/ledger.json` into that projection. The new exit code nevertheless describes the growth worker rather than the persistent ledger, so it now resides in the separate `🎫️gate/🌱️growth-worker/🧬️schema/🔣️.json`, read by its Rust protocol module and TypeScript worker. The only added ledger constant was removed. The resulting ledger file is byte-identical to the earlier c9259214fb58 captured run: 1,738 bytes, SHA-256 `8d04d78a77ca5d909d6f0b863f1fd6c0c12bee87f72070d7601186f4b147001e`. Persistent ledger format and record layout are unchanged. The new exit is a growth-worker protocol addition and requires the new native launcher; an existing launcher still emits its existing failure status.

The current host-capacity schema itself differs from that earlier cut at the normalized `/definitions/Policy` contract projection: three optional backfill timing fields have been added. This task did not change that host schema and the actual embedded contract of installed launcher 7284 has not been established here, so its present compatibility is not inferred.

The macOS-aarch64 source closure reader now reports 195,054 bytes / 17 files for the capacity command and 140,713 bytes / 17 files for the ledger crate (run `20261209T040910377Z-58422-j6w2v2`). The 27 TypeScript tests passed with 144 assertions (run `20261209T040901230Z-58131-74zij4`); the Rust changes remain unbuilt. Added source paths: `🎫️gate/🌱️growth-worker/🧬️schema/🔣️.json` and `🎫️gate/🌱️growth-worker/🦀️.rs`.
