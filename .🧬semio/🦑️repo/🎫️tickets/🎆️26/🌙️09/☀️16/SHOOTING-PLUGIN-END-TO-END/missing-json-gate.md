# Missing JSON Gate

The land gate now receives landMissingJsonFilesV1 from its existing JSON reach module. The implementation uses the existing real-import scanner, inspects relative .json specifiers, reports only absent or non-file paths, and deduplicates each importer/specifier. Existing files with malformed contents remain the separate JSON reach diagnostic.

Four language-neutral cases exercise unused missing imports, a malformed existing file, comment and duplicate handling, and mixed existing/missing imports. The focused Bun test passed eight assertions against both the fixture and the third-party TypeScript parser oracle. A direct dynamic import of the gate module succeeded.
