# Spatial live replacement queue

During a live target or rule edit, `SpatialNester::replace_problem` reconstructs each search lane. Previously each queued instance performed a linear scan of every retained body; across L lanes, Q queued copies and K retained placements this filtering cost O(L Q K). A single ordered set of retained identities is now shared by all lane filters, reducing that portion to O(K log K + L Q log K) while keeping each lane's original order and all solver ownership and acceptance behavior.

A language-neutral fixture covers an edited container and search-lane preference with a pinned copy, retained free copies and unplaced copies. Its recorded complete solver-state fingerprint was captured before the change; the actual-engine standalone asserts the same fingerprint afterward, continues solving, and checks geometry. SQLite independently derives the unplaced identities. The standalone also runs existing reservation and warm replay checks. A native fixture test was added but no managed workspace build was started.

This removes a quadratic filter from a synchronous live replacement; compilation, collision pruning, sorting, lane replay and final publication remain synchronous, and the active Fill lane still has no sanctioned ownership transfer.

The 3D Fill run and revalidation factory expressions also had missing closing parentheses. Both were corrected. The source-closure preflight then read 41 crates with zero refusals; this is a source-reader check, not type checking. Repository limits reported zero units over budget, with a background snapshot promotion in progress.
