# EN 1993 Case Replica Hotspot

The 03:19–03:21 UTC replica wave repeatedly removed empty `cases` fields. Two bounded passes recovered 92 and 17 before/after fields after checking each retained SHA-256 and equality of all remaining JSON. Two remove-joint-row snapshots had no matching local retained files and were left untouched. No paths were missing among 96 recently recorded EN 1993 conflict paths.

The diff JSON schema had misplaced root `cases` in CaseNumberRemoval.required. Restoring it to the root and removing the nested entry made the schema exactly match its verified retained copy; the snapshot schema newer EN 1993 wording was preserved. The last full case contract check still found five before and six after fixtures missing `cases`, with no invalid present values (run 20261211T032145945Z-22298-fbworu). New overwrites continued during the bounded observation, so this is not a stable green result. No replica state or unrelated content was changed.
