# Live Node loader JSX delivery

The shared source closure Node loader and its strict parser import the sibling JSX compiler module. The bootstrap authorizer also imports that module and captures its bytes as part of the compiler identity. The sibling was absent during the 06:34:38 UTC directory inspection and appeared by 06:35:47 UTC, consistent with an in-progress shared extraction. Git history had no committed version of the sibling; the current loader and related source are active shared changes. No source was edited for this investigation.

A direct native Node import of the delivered JSX module and the loader succeeded (run 20261227T063558413Z-14938-ifjemy), including all seven JSX exports and the loader's public exports. This verifies import resolution at that instant; it does not prove a full capture or build. No native or site build was run.
