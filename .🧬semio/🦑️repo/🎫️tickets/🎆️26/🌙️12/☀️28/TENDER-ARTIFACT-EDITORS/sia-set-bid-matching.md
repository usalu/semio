# Swiss SIA set bid matching

The matcher verifies each CRBX component against the corresponding component in the retained invitation. When no retained invitation is supplied, it produces the unpriced invitation from the original tender. The SIA 451 matcher checks the component record stream and requires an explicit contractor price for every position. The package matcher checks the manifest projection and recovered quantities, prices and VAT against those records. It applies the verified unit prices to the original tender rows, preserving row order, IDs and VAT allocations.

The JSON fixture covers three VAT rates, explicit zero and negative prices, inherited and explicit standard VAT, and non-native position codes. The tests independently inspect and repack the ZIP with fflate, then verify both packaged offers and edits to retained invitation members. They reject missing or malformed members, estimate price markers, stale invitations, and changes to metadata, quantities, identity, order or allocation.

All 21 SIA bid, set, offer and exchange tests passed. Strict TypeScript checking passed for the new matcher and its test.
