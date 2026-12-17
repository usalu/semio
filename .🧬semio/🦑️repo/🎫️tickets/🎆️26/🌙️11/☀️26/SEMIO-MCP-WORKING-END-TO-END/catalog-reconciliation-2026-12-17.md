# Exact Catalog Reconciliation

The comparison joins declared command IDs and publisher IDs to one observed SDK catalog hash. It rejects duplicate observed IDs, conflicting declared owners, duplicate publishers and unavailable command inventories. It reports exact owner matches, IDs absent from that catalog, owner mismatches and catalog entries outside the declared command inventory. Execution and mounted interactions have separate acceptance.

The frozen Build44 explicit-native SDK session returned 5,181 entries under catalog hash `3414f7857e7ddefcf6c40814a14b0a532a28a5dd27485274cbf8081dd4b5ae3d`. The original comparison used 10,020 declarations before window actions were inventoried. It produced 2,640 exact owner matches, 7,380 absent IDs, zero owner mismatches and 2,541 other catalog entries. Python's SQLite independently produced the same counts.

| Declaration | Exact owner match | Absent from frozen catalog |
|---|---:|---:|
| Action | 883 | 5,925 |
| App command | 1,752 | 1,454 |
| Mode command | 4 | 1 |
| Plugin command | 1 | 0 |

This compares an older executable with current declarations. Policy, framework injection, capability ID shaping and source revision can explain absent and additional IDs. Classifying actual gaps requires the same-source catalog and an exact projection of the native compiler eligibility rules. Await the stock gateway census before assigning current defects from the join. The 792 window and 303 selection declarations require their own actual mounted-session acceptance.

The ticket comparison is `catalog-reconciliation.mjs`, with two passing tests in `catalog-reconciliation.test.mjs`. Its focused SQLite fixture verifies exact owner, absent, catalog-only and owner-mismatch distinctions. The retained SDK recording carries the launch class and catalog hash.

The authoritative mapping is implemented by the Rust catalog compiler and its framework de-duplication module. The compiler canonicalizes equal window action definitions across each app, prefers a window definition over an app action with the same ID, folds shared framework actions and matching framework commands, then keeps only effective Agent audiences. It can classify an implicitly declared gesture action as Input and retains an explicit audience. A same-source acceptance comparison should use the compiler's own per-declaration provenance before filtering, including original ID, app/window/mode, canonical retained ID, effective audience, inclusion decision, source digest and final catalog hash. This can classify an absent exact declaration as a canonical duplicate, framework fold, policy exclusion or expected Agent capability missing from discovery.

The stock SDK census also checks exact current public tool, static resource, resource-template and prompt identifiers from `sdk-current-surface.json`. A separate Rust registration audit confirmed all 29 tools, seven resources, six templates and five prompts. The neutral mismatch vectors passed against SQLite. The real frozen SDK inventory returned those counts and the older `semio://job/{jobId}` template. The current stock acceptance requires `semio://job/{jobHandle}`, following the actual session-owned job resource. A new gateway still has to execute this check.
# Window action and publication evidence update at 20:42 CET

The current declaration reader includes app and window actions separately. Both generated registry shapes matched the 75 authored publishers in SQLite. The inventory includes 13,191 command or action rows, 3,171 of them authored at window level, and 12,764 distinct qualified IDs. Of these, 208 IDs recur across declarations. The first SQLite query resolved the grouping column to the JSON iterator's internal ID. Grouping by the qualified ID expression now agrees with independent Python counts. The inventory also contains 792 window kinds and 303 selection interactions. Each authored descriptor is recorded with its SHA-256 digest.

The revised SDK recorded 5,181 capabilities from the frozen Build44 control across 52 pages. The verified census writes its ID receipt only after the SDK checks finish, with both generated registry file digests, its catalog hash and any managed serving receipt. The explicit control had no configured-stage or managed-serving receipt. A structural join with the current declarations matched 4,539 rows across 4,457 IDs, found 8,652 rows absent across 8,307 IDs, and found no owner mismatch. The older SDK had 724 catalog-only entries. These are cross-generation observations. Current compiler projection, model admission, entitlement and live invocation require their own evidence. The three reconciliation tests and eight readiness and receipt tests passed.

