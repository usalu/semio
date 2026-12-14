# December 13 Replica Reentry

The coordinator lifted the worker's retirement with HLC `1797176339168-000000-g1-server`. The worker recorded a receive-only rebaseline at 07:39:05 Pacific. Its local sync switch was enabled throughout. The worker's false sync attestation during this period reflected the rebaseline fence. At 07:42 both origins had no queued incoming or unappliable entries and the same coordinator cursor `(1465,13393)` and manifest count of 352,983. The source and head digests differed and verified shared-source trust was still unset.

The live worktree subsequently changed under the automatic rebaseline. The active Play release continued using immutable source `sha256:291bbbfb4a1a78493151d19ef41e2df0653a0c49d942ff593b8ec2621d332998`. By 07:46 the source comparison reported all 352,864 entries checked and 71 queued. This progress counter measures the comparison, while the separate resynced receipt records completed reentry.

The replica preserves displaced files by winning HLC and original path. That key is reusable and does not by itself prove preservation of a given version. The two recovered reports were independently rehashed and matched their original digests. Both preservation archives were syntactically verified and every member's digest and length were rechecked before an exclusive hard link recorded the archive outside the replicated tree and cache. The build lane was still held by run `20261213T145634223Z-5952-hu09no` during both reads.

| Archive under the worker's Semio Application Support directory | Paths | SHA-256 | Repo run |
|---|---:|---|---|
| `cut-rust-291bbb.zip` | 14 | `1fd2535d6b38df8d032f4fe8fb3362703976068b8d723acc9d3e449cde6eabab` | `20261213T154534651Z-59960-33att0` |
| `cut-infra-291bbb.zip` | 19 | `6f5fbd6b1b9c1eefc5034f1f152a30cd990a265088b5fcb24205da1a6f36e018` | `20261213T154651151Z-61682-w6xnd5` |

Both archives contain a member manifest with exact paths, lengths and SHA-256 digests. The Rust and infrastructure inventories record provenance, likely replay boundaries and the newer live versions. Shared source reconciliation requires the rebaseline receipt, a fresh base check and review of the individual hunks.
