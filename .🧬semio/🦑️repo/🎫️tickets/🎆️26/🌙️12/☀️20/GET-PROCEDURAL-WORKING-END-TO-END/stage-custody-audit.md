# Component stage custody

The component pass enters its bounded stage storage scope and continuous floor watch for stage, describe, model, transpile, optimize and browser. The plugin driver separately charged the full compiler workspace reservation for model, transpile, optimize and browser. Their stage bodies already run under the watched scope. The corrected driver uses the existing live workspace borrow plus shared writer for those stages, retaining the issued resource operation, real effects and cancellation. Describe retains its existing emitter owner; cleanup is untouched. Complete and other unwatched stages retain full shared-write admission.

One schema-owned stage name list is consumed by both the pass and plugin driver. A neutral routing fixture exercises direct, watched and full admission paths against the actual TypeScript callback, with SQLite as independent case storage; a cancellation refusal must propagate before the body runs. The test also checks the pass reads the same list and fails closed if the stage scope is unavailable. Before the patch the new law failed because model selected the full shared writer; after the patch it passed 2 tests, 33 assertions, run 20261221T010132770Z-78703-l39n85. The direct driver module import passed, run 20261221T010100237Z-77754-4gkq1t.

The adjacent pre-existing adopted-writer test failed in run 20261221T010100229Z-77753-2rk2tz because it requires an inputPorts declaration absent from the live driver. The same declaration is absent in the earlier sealed 55089add6256 driver, confirming the mismatch predates this patch. No heavy build was run.

Changed files: native-build/component-pass schema and TypeScript owner; plugin driver-stages TypeScript owner; driver-stages tests/stage-custody.json and stage-custody.test.ts.
