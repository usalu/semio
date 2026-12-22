# Settled Component Run Archive

Archived the `l` and `r` files of settled runs wcPmQb5, w3bZF8C and wNdy6G2. The first run ended with a recorded build failure and report; the other two logs ended with cancellation and lease release. The coordinator independently checked that no descriptors were open beneath these exact directories. Sixteen singly linked regular files totaling 166,267,087 bytes were individually compressed into `🗑️generated/settled-run-logs-20261220` (8,955,868 bytes including index). Every archive was decompressed and SHA-256 verified, then each unchanged source rehashed and identity-checked before unlink. The index records original run and path for restoration.

Archived w3bZF8C's `cs` witness directory as one `🗑️generated/w3-cs-clean.tgz` (17,165,595 bytes), with `w3-cs-index.json` recording all 6,554 content identities and original file stamps. Each original was singly linked and matched its SHA-256 filename; every tar member was streamed, verified against its name and indexed size, and each original was rechecked before unlink. It held 68,811,320 logical bytes. Available bytes on the compiler filesystem changed from 4,267,655,168 to 4,357,885,952 during that operation; concurrent activity can contribute.

The active w0Ln6L5 run, wNdy6G2 witness directory, source cuts, shared caches and Cargo registry were not touched. Keep these generated archives until their evidence no longer needs restoration. Scripts in this ticket document the guarded procedure.

## Second settled witness archive

At the coordinator's subsequent instruction, archived wNdy6G2's previously untouched `cs` using the same single-tar and complete per-member SHA-256/identity checks. Its 6,554 singly linked files totaled 68,810,521 bytes; `🗑️generated/wn-cs-clean.tgz` is 17165524 bytes and `wn-cs-index.json` records the original entries. Available compiler filesystem bytes changed from 4,334,727,168 to 4,422,455,296 during verification and unlink; concurrent activity can contribute. Active runs were not touched.

## Additional settled generations

Archived and individually verified 6,555 SHA-256-named witness files from each of w16zEcp and wkaH7G0, totaling 137,676,524 logical bytes, and six compiler logs totaling 71,485,708 bytes. No open descriptors or named leases were observed immediately before each operation. Archives and indexes are under 🗑️generated. Free bytes rose from 4,427,862,016 to 4,515,704,832 for the first witness set and from 4,252,602,368 to 4,343,734,272 for the second amid concurrent activity. The first tar format failed verification and was recreated in ustar before any source removal. Receipts and other generations were preserved.

## Further settled generations

Archived and verified 6,555 SHA-256-named witness files each from wnDQoBy and wYfVQCU, totaling 137,723,804 logical bytes, and six logs totaling 58,282,896 bytes. No open descriptors or named leases were observed before each operation. Archives and indexes are under 🗑️generated. Free bytes rose from 7,030,366,208 to 7,120,613,376 for the first witness set and from 7,120,609,280 to 7,208,583,168 for the second amid concurrent activity. Receipts and other generations were preserved.

## Settled wTMUWQR

Archived and verified 6,555 SHA-256-named witnesses totaling 68,870,465 logical bytes and three logs totaling 47,780,049 bytes. No open descriptors or named leases were observed before each operation. Archives and indexes are under 🗑️generated. Witness removal changed measured free bytes from 7,111,852,032 to 7,200,960,512 amid concurrent activity. Receipts and other generations were preserved.


## Settled codec generations on December 21

The active Layout prototype was approaching the compiler backing reserve. I archived the old closed `wQjW167` and `w7Fs1wN` generation logs and content witnesses after checking their cancellation transcripts, removed lane identities, live lease registry and descriptor tables. The archive is on the independent repository filesystem. All 13,141 members and 240,621,475 logical bytes were round-trip SHA-256 verified before the individual unchanged sources were unlinked. Reported backing headroom grew from 2,694,582,272 to 2,974,388,224 bytes in `20261221T020548756Z-53361-cpqy51`. The current `w1y8B2I` compiler, product receipts and shared unit cache remained outside the archive.
