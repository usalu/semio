# Nx SDK Acquisition Caller Authority

The production host already returns the original native caller from `readNativeCallerAuthorityV1`, but its public host contract omitted that principal. Acquisition checks the exact caller checkout and requires that field. The contract now carries the caller original without synthesizing or widening authority. The injected fixture now uses valid native owner principals, including a snapshot whose declared original checkout is the requested workspace. Foreign checkout and offline refusals remain covered. Python independently checks the checkout roots using its standard path library; the existing oracle independently builds the archive and verifies lock rows.

The original focused Bun suite failed before fetching with `Original native caller capabilities required` (1 pass, 2 fail). After correcting the contract and fixture, it passed (4 tests, 246 assertions).
