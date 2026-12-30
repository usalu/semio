# Shared retained Compare route

The primary PDF 1.7 editor previously selected CompareWork in its local-image factory. The PDF 1.7 profile macro registered compare-document through bounded_view_work, which fell through to the generic reducer and single-turn comparison. The shared factory now selects CompareWork for compare-document in both cases and accepts the payload only from the action of that name. Compare-pick and the dedicated Find replacement branches keep their original dispatch.

The neutral seven-case route fixture checks the worker, accepted payload and preserved work extent through the extracted generic factory with local collaborator stand-ins. SQLite independently selects the route and payload. The original factory reproduced the missing Compare route in 20261228T092427442Z-99388-1eappf. The new shared factory passed in 20261228T092450944Z-1913-5z7v6p. The script confirms the source registration for the profile macro and the primary editor's delegation. No full crate or browser check has run for this change.

The direct synchronous helper still exists outside retained operation dispatch. The shared route gives production comparison an operation context on which a subsequent publication fence can depend. The retained worker still needs its page-word extraction, alignment and retirement split described in the authority audit.
