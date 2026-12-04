# Snapshot digest lane consumers

Within the Repo library production sources examined, no consumer requires a digest receipt root to be the mutable main path or assumes its copied count is zero. The graph snapshot reader uses the receipt's snapshotRoot; reset translation uses the receipt root; receipt copied counts are used for diagnostics or aggregation. The native source check requires matching source root only in root mode.

Existing tests exercise an inline default digest with an explicitly chosen lane, explicit digest without a journal returning no receipt, and advance-level reuse with copied zero. They do not establish both default and explicit digest through snapshotRun with an existing journal-backed base and non-main refreshed lane. Add a focused run-level regression for both modes with a pinned existing base, verify the leased receipt root is not the mutable main path, a real refreshed lane reports its copy count, and graph binding uses the actual receipt root.

This was a static review; no product edits or build were performed.
