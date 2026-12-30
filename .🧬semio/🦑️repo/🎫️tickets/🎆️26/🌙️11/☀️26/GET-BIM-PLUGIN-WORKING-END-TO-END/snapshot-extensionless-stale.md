# Extensionless stale snapshot import

Release 20261227T085148484Z-93828-em8qde's successor encountered an extensionless relative import whose .ts file existed in the live checkout but not in the held cut. The graph service stale classifier tested only the literal path, so it did not ask for a fresh snapshot.

The classifier now uses the existing format-stamps missing-import suffix declaration. It first refuses to claim staleness when a declared candidate is present in the cut, then reports only a regular live candidate physically contained in the checkout. The importer and cut containment checks remain in force; there is no loader or graph admission bypass.

Focused red receipt 20261227T091412123Z-52123-m1pk94: Bun independently resolves the extensionless .ts import while the previous classifier returns no stale result. Focused green receipt 20261227T091529491Z-55628-dt1cso: 4 tests passed, including Bun resolution of .ts and index.ts, transported stale refusal, present-cut and missing-live negatives, and escaping-link negatives. No full build was started for this change.
