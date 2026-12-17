# Puzzle Graph Dependency

The failing importer is under `🌎️hub`, whose package manifest declares the Puzzle workspace and `@semio-tech/puzzle-js` dependency; `🌎️hub/bun.lock` contains the corresponding workspace. Puzzle's package manifest already exports the requested testing subpath. The `✏️s` dependency scope has the package link, but the importer cannot resolve a sibling scope's `node_modules`; the Hub scope has no `node_modules` and the root scope lacks that package.

The narrow managed dependency owner is `🌎️hub`: `SEMIO_LANGUAGE=en repo dependencies sync --scope '🌎️hub'`. This installs the selected owner's locked dependencies, not merely one package; check the dependency partition's capacity before issuing it. This investigation did not run the sync, edit a manifest or lock, or change the canonical testing export. After sync, verify the importer and rerun the managed graph. Scope installation may itself reveal an independent locked-dependency issue.
