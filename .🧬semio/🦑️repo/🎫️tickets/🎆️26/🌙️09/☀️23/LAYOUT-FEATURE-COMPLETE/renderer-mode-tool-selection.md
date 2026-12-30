# Renderer mode tool selection

The refreshed React linker reported that the named-layout callback could not resolve its sibling `./mode-tools.ts`. Importing the missing path through the repository's Node tool reproduced `ERR_MODULE_NOT_FOUND`.

The restored helper retains the active tool only when the destination mode declares it. The shell's existing focused and spawned workspace callbacks clear the tool register when the helper returns null. The callback and other renderer sources were untouched.

The neutral fixture specifies retention for declared tools, clearing for an undeclared tool, empty and missing modes, and an empty tool register. The existing TypeScript runtime loaded the restored module through the repository's Node tool. Its results matched the fixture and an independent Lodash set intersection for all six cases. The colocated Vitest test consumes the same fixture.
