# Response batching recheck

The current table-import retained command still completes CSV/TSV parsing incrementally but calls the synchronous response merge and later constructs the edit in whole turns. Its extent remains derived from payload size alone, although the merge indexes existing responses and questions. Source receipt 20261228T094925985Z-6264-wo2ggk. The smallest coherent change remains the shared cursor, snapshot-aware admission and atomic final emission described in response-table-incremental-plan.md; batching rows alone would not bound a large response, cell, or held snapshot.

The response preview already folds a budgeted count of responses in ReportBuilder::advance. However, each iteration materializes all answer text for one response, and finish synchronously sorts all matching response keys and finalizes all question tallies; receipt 20261228T094950588Z-7448-x1cgup. A correct finer-grained improvement needs retained per-answer state, resumable sort/finalization, charged extent, cancellation and equivalence tests across search/sort/summary cases. This also intersects the existing shared ShowResponses work.

No product change was selected: neither path has an independently verifiable bounded slice under the current no-compiler-lane constraint. No native test was run and no batching performance improvement is claimed.

The existing mounted signature/InkCanvasHost regression suite passed against live source: 7 files and 140 tests, using signature-vitest.config.mts (20261228T095031703Z-9418-jvppbk). This is not a served Forms browser or native guest test.
