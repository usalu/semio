# Guarded Candidate Inventory Gate — December 12

The isolated .cache/guard-cut stage adds a separate held candidate guard. It requires the actual issued base composition and an independently issued candidate source cut under the same invocation and workspace. It checks each managed checkout receipt against its source digest, physically verifies both full snapshots with strict links, reads their complete inventories and requires the candidate ledger to equal the base ledger with exactly the staged writes, additions and deletions. Unmodified files, lockfiles, links and modes must stay byte-for-byte identical. Existing writes retain their base mode; additions are conservatively required to be non-executable. The staged Cargo.lock test verifies a changed lock is permitted only at its staged hash and a different lock is refused. The proof is owned only while both controls and the outer composition scope remain held; it is revoked on success or callback failure, and both snapshots and ledgers are checked again after the callback.

This is an inventory gate on an already held checkout snapshot. It does not construct or seal the candidate, authorize an activation or browser publication, establish the freshness of unmodified live workspace bytes, or enforce that ordinary product directories are disjoint. The current row reader reads each ledger into memory, and full verification is potentially expensive although cancellable and reports progress. A bounded streaming reader and stronger concurrency/ABA guarantees remain before integration. Snapshot metadata and standard prepared-component completion proofs are still required; an inventory match alone is not a prepared-cut owner. No native build, browser publication or live source mutation occurred.

The red run 20261212T062609581Z-41706-8pj3da failed for the deliberately missing module. The final tested stage run 20261212T062855973Z-44836-vjup1e passed both real issued-authority tests; the candidate test had 13 assertions including write/add/delete, staged lockfile and mismatching lock, unrelated row change, forged and expired proof, and revocation when the callback fails. The candidate code was not typechecked: host storage pressure prompted the coordinator to stop before starting a new overlay. After the run an unverified streaming edit was reverted; readback confirmed all eight current staged files match the successful test overlay exactly. The prior base-view typecheck does not cover this new candidate.

The manifest baseline remains the pre-existing cut module base f1918f207907a1909c88b760a8424779352d359b86c9fc459008db6ec0793482; the pre-existing staged copy is unchanged. Current SHA-256 identities, relative to 🎛️commands/🛠️dev/📸️cut/🧩️guarded-stage, follow:

- 🟦️.ts: 8e3012b093191569b93b44a35d27c511f2031280c75fa837b797e8df12f7363e
- 🛡️candidate/🟦️.ts: decb89cde1a1d418496ecc8063cfd433690f50541ce40c24acfb6f6d1c7d1d25
- 🧬️schema/📋️plan.json: e5c1dd1052d7cfc94ceb75acee556352ca79fef1e9c8eb4a8d88b6c1081bde6a
- 🧬️schema/🔣️.json: bb787ddd2bc2911c4a3c05bbb02ebbea13e8ffd7544bbd925092b694047a5974
- 🧬️schema/🛡️candidate.json: 5a09b841d828f899836bc8a612bc87c98d06eb3f0caf34d1336b279ad6689135
- 🧪️tests/🔣️.json: 528e1fd15636fdeb5aba639cf2c6408a8636a07dcbab7208a69af9af6b108185
- 🧪️tests/🟦️.test.ts: 3d69140545b090eaf600b37a05f751d39862b97942878cdfeddff72bb9e696e4
- 🧪️tests/🛡️candidate.test.ts: 387b07e0248d6fd0c8881ffebcad55fbda3cf36603dcd8a6b5434a44a3f740b4
