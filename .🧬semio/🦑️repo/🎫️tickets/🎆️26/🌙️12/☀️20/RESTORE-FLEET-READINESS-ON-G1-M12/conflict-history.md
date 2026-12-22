# Historical Conflict Content

The replica conflict ledger reports the 2026-12-17 losing version of `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/📦️packages/🦀️rust/Cargo.toml` unavailable through the replica. Its SHA-256 is `c3802eff1b1e61403fbd6b5d057153e11ef6d2284a036f7f0bb2e8ac3cfb976b` and equals its recorded base hash.

A read-only comparison through `repo tools exec git -- show` and `repo tools exec node` found exactly that SHA-256 for the file at commit `95907161be5b4d1e8f4c4cca88cc8cc2a9cdf03e` in this machine's Git history. Commit `a4148354808dd81549833809b8df39a44340809e` contains SHA-256 `5373f960a99cb7328ed72e340a8c104825cb0a30d6259a3355434b3db05d4123`, matching the recorded winner. The older bytes are therefore recoverable from local history as observed, even though replica retrieval reports them missing. Git history is not shared by the replica; this finding does not prove that the bytes have another durable copy. No file was restored, and no conflict was acknowledged.

At 23:44 UTC a fresh `repo replica conflicts --json` returned 13,687 rows. Filtering recorded local origins `m12` and `g1-m12` for entries after 23:00 found zero local-loser rows and zero local-winner/remote-loser rows. This only covers recorded ledger entries and does not prove complete capture of unrecorded edits or reconciliation of older conflicts. No conflicts were acknowledged.


At 00:59 UTC a fresh `repo replica conflicts --json` returned 13,687 rows, including 1,191 with winner or loser origin `m12` or `g1-m12`. None had a recording time at or after 23:57:34 UTC, when the second deliberate pause ended (analysis run 20261221T005940835Z-14895-ye0czr). The ledger can lag or omit unrecorded edits, so this is not proof of complete loss-free integration. No conflict was acknowledged or restored.


At 02:27 UTC a fresh `repo replica conflicts --json` listing had 13,687 rows and was byte-identical to the 00:59 listing (SHA-256 `30c4c4f772c2ac1f7c85ec6cc2a8cdeb73aaf80a2c233a9a4210dd836ba0e2ac`), including 1,191 rows with a local origin on either side. This only describes the returned ledger; it does not establish that unrecorded conflicts or unavailable remote bytes do not exist. At 02:27 all four pause-preservation archives still matched their recorded SHA-256 values. No archive or conflict was deleted, acknowledged, or restored over the shared tree.
