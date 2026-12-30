# Complete packed Git custody and refreshed native candidate

## Packed Git custody

The capacity-governed readback `20261227T121404810Z-4250-3zt7l2` acquired its 192 MiB grant and exited zero. It read all 17,887,238,262 bytes of the two remaining packs and two indexes. Each cloned file retained its expected identity and mode throughout. The verifier computed SHA-256 for each complete member and checked the Git trailer. The private readback receipt is `g1-m12-20261227-private-checkpoint-packs-1212/readback.json`, SHA-256 `7452586cadb03a5d4b33dbdf87d7875911bfb007214ba6db1adb2737bea2c355`.

The earlier private supplement had already verified all 277,797,149 bytes of the five other pack pairs. An independent Node check pinned both custody receipts and the new readback receipt, inspected every current private inode, matched each index's pack link and each member's trailer and compared the names with the live canonical pack set. All seven observed Git pack pairs are in private custody and have complete byte verification, totaling 18,165,035,411 logical bytes. Independent run `20261227T125001326Z-48655-z376gm`. The two archive roots and previous [working custody] remain on the same APFS volume.

## Native candidate

The current native worker read can panic before producing readiness rows when an embedded numeric policy field is absent. The candidate adds the composite's existing embedded worker validation at both the streamed read and exact named read entry points, before metadata I/O or reader thread startup. Policy errors propagate to the existing incomplete-observation path. The earlier overlay failed applicability because the shared checkout now includes a fallible roster reader. The refreshed version preserves the current missing/invalid distinction and overflow check, and reuses that implementation for the roster owner digest. The new review overlay is `🗑️generated/native-worker-policy-refusal-1251.patch`, SHA-256 `ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868`.

Read-only whole-overlay applicability passed in `20261227T125131944Z-53025-wusbim`. The language-neutral fixture and Node/AJV model passed eight cases, and the same check confirmed both guard positions and reuse of the current roster validator in `20261227T125156191Z-54383-87qmgy`. A changed positive policy value satisfies the structural guard and remains subject to exact signed-policy comparison. The Rust executable and runtime tests still require a managed admitted build. No overlay was applied to the live checkout.

The [checkpoint-to-native bridge](accepted-checkpoint-native-bridge.md) independently binds the signed canonical checkpoint digest, actual pinned administrator key and durable accepted state. Its scratch suite passed 13 signed cases plus currentness checks. A production accepted-state provider and live cut are still missing.

## Admission

The cache ledger estimated 566,001,664 bytes evictable and 665,477,120 bytes blocked in its measured stores. This status call refreshed a local sealed implementation cache on entry. The separate warden sample recorded another zero-byte reclaim result. At 12:52 UTC the host remained hard with 12,798,230,528 bytes free, below the configured 14,495,514,624-byte threshold even if the full ledger estimate were reclaimable. No deletion was run. The only other mounted volume is the shared fleet store.

The live scheduler reported 15 workers, zero g1-m12 registrations and zero retained-lane properties. The remote audit found peers advertising the target, Cargo and headroom, with no documented exact remote stage reservation or artifact-producing ingress. `repo stage cargo` is the documented local governed route. The still-running local daemon returned a recent heartbeat from PID 8288. Synchronization remains deliberately held and no remote worker state was changed.

[working custody]: visible-working-custody-1240.md

The [held source verification audit](verify-held-source-audit.md) found that native `repo replica verify` uses stateful lock or request handling and its success field can coexist with refused paths. The TypeScript daemon handles the verification request only while sync is enabled. The native held comparison cache is keyed by marker text; an unchanged marker does not bind the compared tree and authenticated cut. Five source-pinned scratch cases passed with the independent SQLite/AJV comparison. No live verify was invoked.

A bounded Rust option probe timed out before it returned, run `20261227T125246806Z-56105-rjtsp9`. A follow-up process check found no surviving process for the exact probe. The remaining observed capacity waiter belonged to another ticket and was left in place. The candidate still has no executed Rust test or native artifact.
