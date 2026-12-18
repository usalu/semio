# MCP Storage Selection Load

The storage retirement owner imported `withNativeStorageSelectionAtV1`, but the backend contract did not define it, preventing the publisher suite and other importers from loading. The contract now applies each selection to its named absolute directories and descendants through an asynchronous local scope. Nested scopes override matching paths; concurrent scopes remain isolated and unrelated sibling paths use their own selection. The directory dispatch lookup also selects the backend using the requested platform.

The existing scoped backend test, a neutral fixture with concurrent and nested scope checks against SQLite, the selected publisher receipt suite, and the physical mutation tests passed together through `repo capacity run`: five tests and 35 assertions. This fixes module loading; it does not establish a retained multi-file catalog generation.
