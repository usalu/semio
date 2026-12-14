# WGPU Candidate Lane

CandidateLane owns a controlled paged list of derived-RetireOwned SegmentRecord values. Each record contains scalar frontier/resource/ordinal metadata and the original PagedBytes page-list; payload bytes move without flattening. A parent slot is funded first, the segment donor moves into a controlled staging owner, then the original paged-list placement primitive moves the staged record. Ordinal, frontier, caller-inspected resource, extent and original custody are checked; insufficient grants leave donor or staging intact. Cancellation closes staging before nested records and structural backing, using the existing controlled retirement owner. Stage, reserve, placement and close expose work/physical demands.

This is custody, not a finished lane verifier: the authenticated WorldResourceView must supply the expected descriptor, and a bounded aggregate FNV pass must compare expected_hash before publication. all_segments_received checks count and extent only and is deliberately not a publication predicate. No active runtime receiver, typed parser or pair handoff changed.

Two native unit laws were authored for ordered two-segment custody, stale/wrong order/wrong resource, denied grants, pointer preservation and staged/committed retirement. They are uncompiled and unrun. The Node order/extent fixture oracle passed run 20261212T160504956Z-3857-k11k3x; rustfmt parsed the final bank and lane sources in run 20261212T160551499Z-4495-mx8scj. Prior bank suite passed in run 20261212T155925178Z-98282-0z1rgd, before these new changes.

## Aggregate Content Hash

CandidateLane now has a session-bound resumable FNV-1a cursor over its ordered retained segment/page/physical-span owners. It checks every segment and page boundary, folds at most 256 bytes per data turn, quotes nested lookup work and depth, and compares both total bytes and expected lane hash. Stale frontier and underfunding leave the cursor in place; mismatch refuses and keeps ownership for funded cancellation. content_hash_verified is only the byte proof: authenticated WorldResourceView descriptor selection and same-generation pair publication remain independent requirements.

The fixture records an independent Node Buffer FNV-1a oracle for abcd followed by éghi: 4dab4ee87e45fdfd, nine bytes (run 20261212T161111048Z-9023-k3e9gb). Native tests now cover exact content success, one-unit-short Work, stale frontier, bad hash and retirement after refusal; they remain uncompiled and unrun. Rustfmt parsed the bank and lane sources in run 20261212T161240627Z-10000-ue34dj. No runtime receiver integration.

Nested record, page and byte-list depth is quoted cumulatively. The final depth adjustment parsed with rustfmt in run 20261212T161318807Z-10607-b57mrh.
