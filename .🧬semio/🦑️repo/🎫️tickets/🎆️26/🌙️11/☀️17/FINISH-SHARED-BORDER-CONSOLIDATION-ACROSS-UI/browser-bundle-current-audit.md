# Browser bundle current checks

The previously reported missing byte range reader is present in the live byte-reference module. The current reader and document-query source typechecked together with zero errors. A focused Bun test exercised empty, interior and cross-chunk windows against Blob.slice and refused a changed revision; all five assertions passed. The query module reexports this path; this does not establish an end-to-end browser consumer.

The live local-site fixture was stale: its browser evidence omitted the required absolute artifact root, its JSON receipt needed admission before its typed selector, and two validation callbacks returned a core list instead of void. The fixture now uses the current contract while retaining all publication, artifact custody, real Vite input and execution scenarios. Before the fix 3 of 7 tests failed and the fixture had 13 TypeScript errors; afterward all 7 tests passed with 117 assertions and the focused fixture typecheck reported zero errors. The test corpus includes SQLite and Ajv comparisons. Production publication code was not changed.

The prior local-site-model-ownership report records the graph and direct site executor evidence; this change does not rerun or alter those flows.
