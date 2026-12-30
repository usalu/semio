# 3D run report wiring audit

The editor assembly registers the report window and includes it in the nest tool's receiving windows. The artifact editor decodes the original tool run and routes it to the report renderer. This is shared editor source; native and browser behavior has not been exercised.

The run job's `hold` and `rebind` clear the view cache, queued chunks and operations, abandon any undelivered outbox, and request restatement. An empty hold releases rows; the session restores a released row from the committed document or its pre-grab working pose. The next step republishes. The source reviewed does not establish whether an already delivered payload is hidden while restatement is pending.

The view cache invalidates both best figures and held-box measurements on those paths, so the next publication recomputes them. Best packed volume is separate from held-box intersections. Report conflict rows are currently labeled as best even though session conflicts include held copies; they should instead identify current pinned/held conflicts.
