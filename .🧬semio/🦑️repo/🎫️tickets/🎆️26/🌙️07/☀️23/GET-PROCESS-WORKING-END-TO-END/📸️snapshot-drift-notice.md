# Snapshot Drift Notice

Capture and journal advance limit the `moved` receipt list to the configured example count. `snapshotNoticesV1` reported that list length as the total number of changed files. The English and German notices now identify the count as recorded examples.

The existing notices fixture includes a three-example inconsistent receipt and expected text in both languages. Its focused test failed before the wording change and passed afterward: two tests and eleven assertions through `repo tools exec --light bun -- test`.
