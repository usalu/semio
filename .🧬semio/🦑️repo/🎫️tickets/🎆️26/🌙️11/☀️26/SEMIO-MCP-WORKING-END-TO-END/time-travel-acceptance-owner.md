# Time Travel Acceptance Owner

The Note graph run `20261220T135419153Z-5364-lggyvi` refused a missing time-travel acceptance import. Its authored fixture requires at least one verdict, no failure, uncaught error or hard fault, no cancellation, and no navigation invalidation. The restored owner implements that exact predicate. The real probe already tracked and logged `invalidatedBy` but omitted it from its returned summary; it now returns that value to the acceptance caller.

The authored acceptance suite also imported a missing step-plan owner. Its fixture requires distinct numbers for scenario steps, the universal journey and the console digest. The restored plan and actual runner now dispatch by step kind, so a scenario's step 24 or 9 cannot replace a shared journey. A relative-import scan of the time-travel subtree found no other missing imports after these changes.

The focused acceptance suite initially failed on the missing imports and then passed three tests and 23 assertions, using the existing neutral case files, an Ajv JSON Schema oracle and an independent SQLite step-number oracle. No graph planning, browser test or native compilation was started for this repair.
