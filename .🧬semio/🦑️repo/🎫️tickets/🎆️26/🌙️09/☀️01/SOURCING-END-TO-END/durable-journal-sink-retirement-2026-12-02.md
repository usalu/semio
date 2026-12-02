# Durable Journal Sink Retirement

The terminal Store sink now supports selected physical and Work quotes and a paid one-step close. The helper keeps the caller's `Option<Box<dyn DurableOwnedGroupJournalSinkV1>>` resident and releases the actual concrete Box layout only after its subowners are empty.

The DB actor sink validates an exact borrowed mailbox allocation and generation before returning its nonfinal Address alias. The ArtifactHandle wrapper additionally validates the same live mount counter and registry against the caller's live handle. It returns the inner Address and Box, the cloned mount lease and its exact document String capacity, and finally the outer Box in separate turns. The live handle remains borrowed throughout, so neither returned alias can be the final owner and lease drop cannot unmount the document. An absent, wrong-type or foreign pin refuses before mutation.

The independent DB actor law covers wrong pin, zero Work, short physical grants, paid alias return and exact concrete Box release. A DB engine law uses actual same-mount and foreign ArtifactHandles to cover the four wrapper turns, denial at each, physical receipts and the live mount count. Coordinated native checks are pending. The caller must retain the sink, exact handle and original receiving frame through each Construction post.
