# PDF retained graph and attachment units

The promoted owner made `semio-s-artifact-stdio-pdf-mut-family-11` exceed all three source-unit limits: 5,573/4,000 active lines, 334,294/262,144 bytes and 38/32 source files in its test unit. Its existing graph-projection dependency cannot absorb the graph: before this split it was already at 4,026/4,000 active test lines.

The existing retained graph and compressed-length source, together with the interpreted-stream cursor and its tests, are now owned once by `semio-s-artifact-stdio-pdf-retained-graph`. It reuses the existing Xref projection, snapshot, model, inferences and framework-value types. Family-11 reexports the same import modules from that leaf. The preparation cursor’s existing marker and allocation helper became public so the importing leaf can use them across the crate boundary. The promoted attachment owner and copy are owned once by `semio-s-artifact-stdio-pdf-attachment-import`, which depends on the new graph leaf, existing schema/lexer and scheduler owners. Family-11 reexports its admission API; no Tender action or UI is mounted.

After both cuts, `repo limits --json` reports no overages for the three affected packages; family-11 is near at 31/32 source files. Offline pinned `cargo metadata --locked` succeeded in run `20261229T202047992Z-33560-d50rb7`. A lock comparison shows exactly two new local path packages and the two corresponding family-11 dependency edges; existing package versions, sources, checksums and unrelated dependency lists are unchanged. The production copy source’s real-Job suite passed 14/14 after promotion, in run `20261229T200110331Z-81139-7rk0ls`.

The two new leaves and complete parser have not yet been compiled. Authenticated parser session 27713 / PID 11977 remains queued; its command names the live PDF workspace manifest, but it started before this topology change and the parent lane’s source identity has not been established. A lightweight capacity-managed graph AST/path check is also queued as session 92614. The tiny and 71,795-byte attachment probes require a real compiled parser. The existing graph-projection over-limit finding is pre-existing and has not been altered in this split.


At 20:44 the authenticated parser session 27713 was admitted and began checking `serde_core` and `serde`; earlier exact local PDF lock metadata passed. The command points at the live workspace manifest. It has not yet reached either new PDF leaf, so the build’s coverage of the updated source cannot yet be asserted. The graph leaf AST parse finished successfully in run `20261229T202124938Z-34832-g95ph4`; it checks syntax/path loading only.

Fleet host telemetry identified g1-m01 and g1-m12 as free, but `repo fleet why-not-ready` rejected m01 because the operator disabled readiness roles (`SEMIO_READY=off`) and m12 because readiness was unverified with a 10,907-minute-old record. No remote duplicate was submitted.

At 20:47 the same admitted parser check had reached 42 `Checking` lines, all framework/dependency crates, with no error or PDF leaf yet. No duplicate parser run was started.
