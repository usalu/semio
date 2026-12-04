# Typecheck Generator Contracts

The canonical taxonomy contains 39 generator contracts, including three external contracts with null targets. The typecheck reader now retains only string targets and omits null owners.

The focused fixture exercises a definite producer, a null external target, and an absent target. An independent SQLite JSON query verifies the producer selection; import resolution checks that the external output does not request generation. The canonical taxonomy test verifies 36 producer rows.

Before the fix, the focused test failed with a null target and 39 instead of 36 contracts. After the fix, `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/🧪️tests/🟦️.test.ts` passed both tests.

## Broader generated-owner verification · 08:47 CET

The broader generated-owner selection recorded 12 passing cases, including real producer declarations, partial receipt settlement after failure, and sharing owner receipts between frozen lanes. The host Warden stopped the lightweight Bun process at 348 MB under pressure before its terminal verdict. This was an interrupted run. The same selection is queued with a 768 MB managed grant in session 93958. The separate focused external-generator regression already completed with two passes and six assertions.
