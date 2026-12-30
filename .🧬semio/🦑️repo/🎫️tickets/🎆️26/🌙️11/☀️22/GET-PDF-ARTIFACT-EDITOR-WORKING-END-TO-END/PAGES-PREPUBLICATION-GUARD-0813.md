# Pages checkout prepublication guard

The handoff now fingerprints the precise manifest bytes used for planning and revalidates the manifest entry and all planned destination paths after staging, before the first checkout write. Revalidation covers retained assets, replacements and obsolete paths. An unrelated README edit stays outside the reconciliation.

The old implementation admitted a modified manifest, an edited retained asset and a deleted retained asset between planning and installation. With a directory created at the first-install manifest path, it wrote assets and then failed trying to publish the record. The current installer refuses all four cases before publishing. The exact Python regression passes eight neutral cases, including unchanged replay, changed replacement, obsolete-path edit and unrelated README edit. SQLite independently validates the expected transition decisions. The original Python handoff suite, third-party parse5 link oracle and the dual-reader installed-projection test also passed. The focused release and evidence suite passed 108 tests.

The revised installer dry-ran the existing 241-file checkout and verified its sealed projection at 120,546,938 bytes with zero changes or removals. The production checkout was read only. The guard covers drift up to the prepublication check. Multi-file checkout updates still use ordered individual renames, and externally visible atomic deployment depends on the publisher's publication mechanism.

[Neutral cases](pages-publish-guard.json) · [Regression](pages-publish-guard-test.py) · [Handoff](make-site.py)
