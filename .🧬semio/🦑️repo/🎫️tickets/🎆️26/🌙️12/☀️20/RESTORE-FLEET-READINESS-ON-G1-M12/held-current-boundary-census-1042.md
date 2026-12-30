# Current boundary census of the held queue

The generation 8997 census accounts for all 42,324 held rows under the current authored root ignore policy and the independently pinned 2,545-name recovery exclusion inventory. It treats all Git realms as out of scope for recovery apply, even where an ordinary Git boundary might accept an entry. It checks case-normalized exact, ancestor and descendant relationships with the exclusion list. The lookup opens no candidate working file. The policy digest is `ef6daf1a8565e871375fd43d35560f8de26acccb4f89a551f2c56cab04f43fb0` and the exclusion digest is `a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3`.

| Disposition | Puts | Deletes |
| --- | ---: | ---: |
| Git realm | 10,466 | 1 |
| Local-only state | 54 | 1 |
| Protected relationship | 2,017 | 475 |
| Current root ignore rule | 649 | 0 |
| Awaiting authoritative cut and preimage evidence | 28,588 | 73 |
| Total | 41,774 | 550 |

The count is 13,663 deferred or excluded and 28,661 awaiting further evidence. A row outside the exclusion categories has no authority for staging or application. The operator must still verify the signed cut and the exact full event, check the current preimage, and prove repeatable fencing. The census uses root authored ignore handling and conservative recovery exclusions. It does not claim nested Git ignore equivalence or classify historical authorship.

Run `20261227T104103437Z-41958-pvxri1` used the actual boundary module against the pinned queue and policy. A separate raw read reconciled the tally with the pinned inventory, the complete put/delete totals and the Git-realm count and rechecked the policy digest, run `20261227T104202120Z-46053-al4efb`. [The indexed event verifier](journal-event-inclusion.md) has signed scratch coverage for exact full-line inclusion, including altered base and set metadata with the same winner projection, and offsets before or inside the held window. None of these checks applied any held row.

The [new put custody report](held-new-put-custody-1041.md) verifies private copies of 1,047 working files from the 1,170 newly protected queued put paths, totaling 22,494,465 bytes. The other 123 observations remain deferred through root and boundary exclusions, a sampled absence and an uncertain path.

The [scratch handoff](stage-handoff.md) now requires indexed full-line inclusion before consulting the normalized winner and anchored working preimage. Run `20261227T104320435Z-50907-y9e51x` passed 27 synthetic cases and optional checks against the real compact 2,545-name inventory. Altered base or set metadata with an otherwise unchanged winner, interior offsets, malformed scope overrides and wrong exclusion pins all refused. Full current peer causality, physical hold and observer authority still require production evidence.

At 10:43 UTC, the scheduler answered with 15 workers and nobody under g1-m12. The preserved Git index, recovery marker and local published head matched their pinned digests. Sync remained deliberately disabled, and the source trust verification timestamp was absent. Run `20261227T104325064Z-51288-i3cze6`.
