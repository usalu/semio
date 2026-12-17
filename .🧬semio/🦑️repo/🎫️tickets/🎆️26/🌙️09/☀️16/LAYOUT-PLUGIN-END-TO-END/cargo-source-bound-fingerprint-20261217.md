# Source-bound Cargo fingerprint workspace

Run 19's frames fingerprint records absolute paths under old cut d59e8cc0ffa9, including its 4927-byte root and old blake3 checksum. New cut ae511d29f733 has a 4985-byte root with the original module. Cargo checked the still-present old absolute paths and marked the shared lane artifact fresh; the failure was not established as a unit-cache restore.

The ordinary descriptor authority now carries the digest of its actually held verified snapshot. Product-lane pre-wait and acquisition include that digest and exact snapshot root in their existing schema-owned product identity, ensuring changed cuts or changed physical source paths select distinct same-length compiler lanes. Issued playground artifact cuts use the same path; the held-cut path also includes its root. Compiler receipt and target custody checks remain in place and the content-addressed unit store remains shared. No cache content was changed by this source fix.

A neutral fixture and schema exercise same cut/root and changed digest/root. A focused harness of the actual product-key function passed six assertions against SQLite. No managed build ran for this change; Run 20 may have captured an earlier source cut.
