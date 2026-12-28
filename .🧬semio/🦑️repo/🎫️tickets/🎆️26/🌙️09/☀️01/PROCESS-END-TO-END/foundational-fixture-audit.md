# Foundational Rust include fixtures

The scoped include audit identified nine distinct missing fixture paths under shared Pack, Replication, Value and UI; one Pack fixture has two consumers. The placeholder `…` was excluded. All nine were still absent on the live tree after the peer checks.

Fleet read results from reachable g1-m01, m02, m05, m06, m07, m08, m10, m11, m12, m14, m15, m16, m17, m18, m20, m21, m22 and server did not yield two matching copies for any path. The native-chunks Pack fixture existed only on m15 (SHA-256 `dc38a4bf7991dcc3d8e153d86c6a69f4c0684a37f46143af4a3c65f6d0412435`). The Value step-work fixture existed on m11 and m18, but their hashes differ (`334f9cb35f2eb7d2e3b513f6654e73f1e23bd111e2f8161db0bc9b60ba75e563` and `0f70eb962d700ce33724815ccf2d4abc346869dcfe131bb235cd74c0552e1377`). The three UI staging fixtures were present on m20 and m21 with different hashes for every corresponding path. Both Replication fixtures, Value own-recovery, and UI funded-scene-turn were absent on all those peers. m19 is not enrolled; m04 and m13 report stale mesh entries.

Because the assigned restoration authority required matching peer bytes, none were written and no compiler was launched. The candidate differences require their active source owners or additional matching authorities, not an arbitrary selection. The complete paths remain in the ticket audit input `🗑️generated/rust-includes.json`.

## Pack candidate verified and restored

With the coordinator's subsequent authorization for a one-peer candidate plus exact consumers and independent checks, the 356-byte native-chunks file from g1-m15 was restored exclusively, unchanged. Both current Rust consumers match that peer byte-for-byte (operation-pages SHA-256 `c3f895fb442f9b0573f49246b898950b7329093785e53a3038dad99e99d8c5d7`; borrowed cursor SHA-256 `2e3c5d5a9f2ff43b5c4e6b0e1e23f700054cd74f9e2762cd2b0814a20db741bd`). Fixture SHA-256 remains `dc38a4bf7991dcc3d8e153d86c6a69f4c0684a37f46143af4a3c65f6d0412435`.

Independent Ajv schema validation and streaming UTF-8 byte-window checks confirmed each chunk concatenates to its declared text at windows 1, 7 and 64, including empty and multilingual cases. Run 20261228T051941432Z-7859-tuciaj passed 1 test / 15 assertions via `repo tools exec --light bun -- test`. This validates the sample and boundaries, not the Rust encoder; no compiler was launched. Remaining eight fixture paths are unchanged.

## Value step-work reconciliation

The m11 and m18 Value candidates differ but both satisfy the live `RetirementDemand::step_work` law: saturating `copyBytes + depth + 1`, and work no greater than half of `turnFuel` rounded up. Both peers' Rust consumer and law implementation match the live files exactly (SHA-256 `76f2ee59d58b26c3bc1535f2112646b0befdf0f135714c4717ff76adada696bf` and `d3cebf2d14f08e7311100e79c0666a946b8b43e3652758ff406b1fc8a760720d`). The unchanged m11 fixture was chosen because it exercises empty work, large allocation and release without copy, a mixed step, and the exact receiving half-fuel boundary; its SHA-256 is `334f9cb35f2eb7d2e3b513f6654e73f1e23bd111e2f8161db0bc9b60ba75e563`. The alternate m18 picture-oriented rows are also mathematically valid; their difference does not establish an erroneous candidate.

Run 20261228T052221187Z-15313-0c4bst failed on the missing fixture before restoration. Run 20261228T052241870Z-16352-syiz1o passed an independent Ajv schema and SQLite arithmetic/half-fuel oracle, including boundary and large stock coverage (1 test / 14 assertions). No native compiler or runtime edit was used.

## Original receiving recovery vectors

No authoritative `own-recovery.json` appeared in the prior 18-peer sweep or a fresh m15/m18/m21/m22 read. The live test uses exactly four booleans for unanchored, anchored-empty, anchored-request and cleared-request states. The current `SharedFrame::frame_pending` is false when unanchored; when anchored it returns `NativeReceivingChild::pending`. The default child has empty effect and absent request/demand/recovery/binding, setting a request makes it pending, and clearing that request returns it to empty. This completely specifies a newly authored neutral fixture: false, false, true, false. The new file is not represented as a recovered peer original; SHA-256 `480c63fd6ba30f0b790940b410bf6db1aed402388b9c418d692145e4fd923a7d`.

Run 20261228T053534465Z-51857-x5nj4a failed because the fixture was absent. Run 20261228T053548660Z-52615-lxwaj4 passed independent Ajv closed-schema validation and SQLite Boolean state evaluation (1 test / 5 assertions). This checks the vectors, not the unsafe Rust frame behavior; no native compile or runtime edit was performed.
