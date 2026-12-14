# Lane TS3: test-entry splits for C5 (value), C6 (pack/io/replication/manifest), C7 (3d) (12/12)

## Outcome
No crate of C5-C7 was brought under its limit. Every attempt was reverted, so the tree is back at its pre-lane state, apart from the files listed under "Kept". The mechanical approach (mount the in-crate tests in a sibling companion crate that sees the crate only through its public API) does not converge for these crates.

## What was tried
- A generator (`🗑️generated/ts3/gen2.py`) finds the test-only files of a crate with the BND counter (`tfiles.ts`), resolves the module that declares each one, creates `🧪️tests/🥣️companion/📦️packages/🦀️rust` (Cargo.toml, project.json, `🦀️.rs` with one wrapper module per mounted test), unmounts the tests from the lib, and registers the member (`reg.py`: `🧰️framework/Cargo.toml`, `📋️build-owners.json`).
- It was applied to 13 crates: mesh-document, pack-record-retained, pack-record-encode-cursor, manifest-app-surface, replication-mutation-messages, value-retained-clone, value-factory, value-native-encoding, brep-queries, brep-intersect, mesh-clipping, brep-curve, brep-engine (`semio-framework-3d-brep-engine-unit-tests`, because `-tests` already exists).
- Compile results (`repo cargo ... check --keep-going --tests`, runs `all2..all8`): mesh-document 199 errors on first compile (132 private fields, 65 private methods); after fixing mount paths and relative imports the other 12 still gave 5 to 330 errors each (mesh-clipping 5, brep-intersect 17, brep-queries 37, brep-curve 39, brep-engine 75, value-native-encoding 72, messages 80, encode-cursor 91, retained-clone 96, factory 129, pack-record-retained 162, app-surface 330). The dominant classes: `module X is private` (370), unresolved parent-scope imports, private fields (`NativeEncodeControl.scoped_allocation`, `Brep.native`, `NativeForwardedEncodeContinuation.receipt`, `SnapshotReadLeaseRegistry.state`, ...).
- Cause: the remaining in-crate tests are whitebox laws. They were already left in the crate when earlier lanes moved the public-API tests into companions (io-sqlite-snapshot's companion says "mounted unchanged ... through its public API only"; value-native-decoding, brep-engine and value-tests already have companions). Making them compile outside means widening visibility (`pub mod`, `pub` fields) of kernel internals, which is a product API change, not a test move.
- Also found while trying: `value-native-decoding-tests` and `brep-engine-tests` already exist as package names (collision); a `testkit`/`original_factory_fixture` module that looks test-only (`cfg(any(test, feature = "testkit"))`) is public API consumed by TS4 crates and must stay in the lib (restored twice after a peer merge dropped it, see coordination.md).

## snapshot-read (worst, 24.4 %)
Measured 23 files / 326188 B / 3395 L against 32 / 262144 / 4000. Non-test closure 226779 B (86.5 %). 99 KB of test code; 49 KB of it (registry-lock 12.4 KB, os-store return tests 23 KB, registry-birth 14 KB) reads private registry state (`registry.state.try_lock()`, `lease.index/generation`, `lease_generations`, `returned`), so it must stay beside that code. The public-API remainder (~45 KB + 14 KB fixtures) was prepared in a companion and reverted: it alone leaves 267 KB, still over.
Needed: a domain seam split (SP2 style). The registry core (`🦀️.rs` lines 74-605: slot pages, state lock, `SnapshotReadLeaseRegistry`, owner, lease) plus the store `🔒️registry`, `🧾️return`, `♻️retirement` modules and their tests become `semio-framework-value-snapshot-read-registry`; `SnapshotRead`, `ErasedSnapshotRead`, staging, source, duplicate and field-clone stay and depend on it (needs `SnapshotReadLease`/`SnapshotReadReturn` fields `pub` for `SnapshotRead::new`).

## Per-crate seam recommendations (measured with `🗑️generated/ts3/m.ts`, non-test closure in brackets)
- value-retained-clone (33 files / 319842 B; non-test 20f/209879 B): files axis is the breach. Seam: `🚚️bulk-vec`, `🌱️dynamic`, `🧺️std-collections`, `🧮️scalar` (all with their tests) into one `retained-clone-collections` crate.
- value-factory (290072 B; non-test 176104 B): seam `📦️owned` (36.6 KB + 25.6 KB tests) and `🚼️construction` (24.8 KB + 10.5 KB tests).
- value-native-encoding (276626 B) and value-native-decoding (263654 B, non-test 258739 B = 98.7 %): split `🛂️allocation` (+ `📦️slot`) out of both; decoding's non-test code alone is within 1.3 % of the limit.
- value-tests (271256 B, pure companion): move a third of the `[[test]]`/mounted modules (88 KB `♻️retirement/🧪️tests/🔬️unit` alone) into a new `value-tests-3`; no private access involved.
- pack-record-retained (274998 B; non-test 176116 B): `🫴️receiving` tests are 45 KB; seam `🫴️receiving`.
- pack-record-encode-cursor (265447 B; non-test 151782 B): tests 114 KB; the paged-text rigs (`encoder-rig.rs`, `native-rig.rs`, 49 KB) are `include!`d helpers and move together with the cursor tests.
- io-control (268991 B; non-test 147489 B): RTC owns the io-control fixtures; tests 121 KB (`🧾️failure` 35 KB, `🛫️snapshot` 20+10 KB). Not touched.
- io-sqlite-snapshot (262589 B, 445 B over; non-test 237691 B = 90.7 %): the three test files (`🧵️paged-text/🧪️.rs`, `🧪️support.rs`, `📦️blob/🧪️.rs`) use `pub(super)` helpers; blob test alone (4955 B) gets under 100 %, 90 % needs a lib seam.
- replication-mutation-messages (263108 B; non-test 177791 B): tests 85 KB; seams `📤️publication` (22 KB test) and `♻️retire` (14.5 KB test).
- manifest-app-surface (4037 L; non-test 2124 L): tests 1913 L, `🔬️app-label` 979 L alone; public-API candidates exist but `testkit` must stay in the lib.
- 3d brep (lines axis, non-test lines in brackets): brep-intersect 4417 [3839]: split `🏄️surface-surface` (about 1500 L) as its own crate; brep-queries 4269 [3526]: split `📏mass-properties` (272 L tests); brep-engine 4221 [3988, 99.7 %]: split `⏱️operation-jobs`/`🚚️shape-exchange`/`🔎️analysis-session`; brep-curve 4156 [3033]: split `🪢️bspline`+`✂️curve-ops` (708 L tests); mesh-clipping 4230 [3568]: one 640 L / 37 KB test file, seam on `✂️partition-difference`; mesh-document 262222 B (78 B over; tessellation tests are 55 KB but need private structure access).

## Kept
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🛂️allocation/🦀️.rs` and `🫴️recipient/🔁️continuation/🦀️.rs`: test mounts re-added at file end (value-native-decoding), same content as before.
- Restored mount lines appended at file end where peers had edited the file since 12/11 (retained-clone `🧺️collection`, factory `🚼️construction`, arc-custody factory, messages `✂️clamp`/`📤️publication`/`🔗️concat`).
- Tools for the next attempt: `🗑️generated/ts3/{m.ts,tfiles.ts,gen2.py,reg.py,fix.py,restore.py}`. `m.ts <Cargo.toml> -v` lists the closure with N/T marking and sizes.

## Verified-by / Not done
- Every number above comes from `limitsMeasureCrateV1` through `m.ts` before any edit. No "after" measure exists because nothing was kept.
- Revert verification: `repo cargo check --keep-going --tests` on the 13 original crates (`rev1.txt`), see the result section appended below once it finishes.
- Not done: all splits above; `Cargo.lock` of `🧰️framework` was touched by cargo while the companions were members and may carry stale entries for the removed companion packages (cargo drops them on its next resolve).

## Hybrid results (12/12)
- value-tests: 271256B/2897L -> companion 182420B/1820L + new companion-3 101866B/1235L (semio-framework-value-tests-3, retirement unit laws; needed a retained_clone shim module re-exporting FixtureSource/FixtureSourceBirth). check --tests green.
- io-control: 268991B -> 227706B/1517L (86.9 %); failure tests are now [[test]] native-snapshot-failure using the public API; check green; 15 passed.
- Not yet done: snapshot-read registry seam split, other hybrid moves for the remaining crates listed above.

- mesh-document: fixed 5 test errors in tessellation tests (step arity + mut borrows); check --tests green.
