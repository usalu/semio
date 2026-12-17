# relinkDependencyOwnerLinksV1 is not a function (g1-m04, native stage)

## Root cause
No source defect in the current tree. `relinkDependencyOwnerLinksV1` is exported by `📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts` (line 311) and imported only by `♻️collection/🧪️tests/🔗️relink.ts`. The fault text names a call `relinkDependencyOwnerLinksV1(join(home, "m"), root)` that exists nowhere in the repo (rg incl. `.cache/f/code` snapshots and tickets: only the definition, the test, and notes). The sibling command owner `🏗️build/⌨️command/📦️dependencies/🟦️.ts` uses `join(home,"m")` but calls `repairDanglingDependencyLinksV1` and `unbindUnresolvedDependencyLinksV1`.
The caller therefore came from a mixed generation on m04: a caller file from one tree combined with a collection module from another (the live replica was rewritten with older bytes by workers while this function was being added). The name was not renamed; "V1" is the repo-wide naming convention, so nothing was renamed or aliased.

## Sealed snapshot
The 4 sealed code snapshots in `.cache/f/code/*/files` that contain the collection module all export the function. m04 itself was offline, and its fault record (9.4 h old at 15:15) was stale, so the sealed copy on m04 is the carrier of the mixed code, not this tree.

## Fix
None needed in source. Reaching m04: restart it on the current tree so the replica copy and its sealed snapshot are rebuilt from one generation (the replica daemon then delivers the module with the export). Add a caller only when the dependency owner lane wants relink wired into `repairDependencyLinksV1`; none exists today.

## Files touched
None (this note only).

## Verification
`bun test ./🧪️tests/🔗️relink.ts` in `♻️collection`: 2 pass, 0 fail, 42 expects. repo MCP tools were not used (earlier tickets report the TS tool loader failing with exit 75).
