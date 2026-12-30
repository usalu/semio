# Catalog selection generation

Build planning and Play readmission now use the same committed catalog document that carries deployed entries. Its closed schema also carries source owners, the complete source playground roster and channel diagnostics. The generator computes the source roster once, then publishes all of those arrays together.

The build planner reads source targets and source playground variants from one snapshot. This keeps a withheld variant available for rebuilding its owner. Filter resolution uses the supplied selection instead of reopening the separate playground file. Serve freshness supplies its already captured projection to the filter resolver.

Play readmission reads its source owners, playgrounds and diagnostics from one snapshot. It still inspects the actual committed descriptors and repeats inspection after the describe and regeneration steps.

Hub bootstrap component, descriptor and selection preflights now read their registry entries from the committed snapshot. Retained-cut callers read their retained tree. Distinct live preflight calls each capture their own committed generation.

The actual build planner returned a mixed source and playground view before the change, failing `20261227T152438439Z-84336-2lz9i4`. Readmission skipped the stale selected owners when a separate diagnostics file had advanced, failing `20261227T152449649Z-86080-qs2v62`. The withheld playground regression failed `20261227T152659623Z-4079-rzz315`. Hub component preflight saw a separate empty registry while the committed document named the selected owner, failing `20261227T152928864Z-24934-w2ycz1`.

The targeted run `20261227T153012820Z-31070-zi7hqf` passed 33 tests across eight files. It covered the production planner, readmission, Hub preflight, concurrent catalog publication, issued writer lease, bootstrap refresh and session reader. The planner and lease checks use SQLite as an independent oracle. The readmission test compares its result with the existing Python oracle.

An in-memory render of the actual workspace in `20261227T152819937Z-15572-zwwb4l` produced 78 source owners, 160 source playgrounds, 77 diagnostics and one currently deployed entry in a 155705-byte combined document. The test confirmed the snapshot arrays exactly matched the generator's separate source, playground and diagnostics outputs. It wrote only a temporary test copy. Production catalog publication and mounted verification remain pending.
