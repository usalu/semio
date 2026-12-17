# Snapshot Coordination Pruning

Both snapshot lane collectors treated the incremental queue and readers directories as ordinary lanes. The queue is named by the configured incremental lane and queue suffix; readers use that lane plus `.readers`. The remaining incremental paths are files, the main lane itself, or already excluded lock and hidden directories.

Both collectors now share a narrow directory-role check before computing surplus, recency or pressure. Existing lease, quiet-time and mount checks remain in place. A language-neutral fixture and SQLite oracle exercise both backing-prune implementations with the reserved directories and ordinary eligible directories, including an unrelated `.queue` lane.

A focused probe run through `repo` passed against the SQLite oracle and both actual backing collectors. It uses a census timestamp one second ahead to avoid filesystem timestamp precision making a just-created lane appear younger than the census. No broader test or build was run.
