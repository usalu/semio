# Instance app source admission

Snapshot `d2b192acfa05` refused `semio-plugin-instance-app` at 263,663/262,144 source bytes and 15/32 files. Its exact source snapshot remains in the `repo` slot. The live manifest and all directly path-mounted module files inspected match that snapshot except `📥️staging/🧬️composer-api/🦀️.rs`, which is 38,056 bytes versus 43,366 frozen. The estimated current admission is therefore 258,353 bytes, 3,791 below the cap if the remaining admitted inputs are unchanged.

The concurrent edit moved `OwnedChildQueryFrame` and its paid construction and retirement responsibility to the existing `semio-plugin-instance-children::children_query_frame` owner; the app re-exports it. It also changed paged root binding. No production edit or compiler run was made in this audit. Actual fresh source admission and lifecycle tests remain necessary; the estimate is not a build result and files are concurrently changing.
