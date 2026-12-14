# ZHO Polyline Profile Review

Read-only review of staged updates SHA 67db478f889bcdeeb458a447fa22dbe07d1cdc65deda39588c36d7ce82abad2f atop writer 8abc141a. No build.

In staged IFC writer, `receive_profile_of_step` (lines 1275–1283) charges eight work units in one operation before validating the writer-local outer row, its five references, closure and existing point rows. A grant with fewer than eight available work units cannot progress; the integration must quote at least eight plus its source-validation cost, or split the validation into retained turns.

The profile API accepts a numeric outer ID, so a foreign graph with a colliding row number is not distinguished by that parameter alone. The caller must bind the issued source and use `verify_closed_polyline_receipt_step` (4062) against the actual expected five source-derived point IDs before profile admission. In the inherited receiver, `receive_polyline_step` returns true for any already-populated receiver ID at line 816 without checking that the current writer contains the receipt. Do not use this return alone as same-graph evidence.
