# List Delta View Duplicate

The immutable WASI cut `ce5ff20d74ef` produced E0119 for CollectionFoldersDelta, SpaceCollectionsDelta and SpaceExtensionsDelta. Each uses `list_delta!`, whose native arm contained two equivalent `ListDeltaView` implementations. The live file retained both: removed the previously restored ordinal-named implementation and preserved the concurrent first implementation. No Collection or Space source was changed.

A focused static check found exactly one macro implementation with all 13 trait methods present once (run `20261220T124421581Z-14233-i30wjm`). Existing retained Vec/Paged list laws provide semantic coverage, but were not executed here. The coordinated WASI build must confirm compilation.
