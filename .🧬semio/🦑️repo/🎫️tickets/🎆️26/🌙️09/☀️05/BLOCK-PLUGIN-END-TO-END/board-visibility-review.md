# Board and visibility review

Reviewed the changed 2D board projection and 3D representation visibility paths without running builds. The editor board projection marks nodes, edges, and handles unselectable and supplies no active utility; `interactive: true` alone therefore does not enable handle selection or direct editing. If the intended board is an interactive editor, wire selection and mutations through the board interaction contract and add a host-level interaction test.

The 3D quick selector reserves an item id `all` and empty value without protecting against representation ids with those values. A representation named `all` duplicates a select item id; an empty representation id collides with show-all. Reserve or encode control values separately from arbitrary representation ids, and test both cases.

No compile check was run; the coordinator is handling builds.
