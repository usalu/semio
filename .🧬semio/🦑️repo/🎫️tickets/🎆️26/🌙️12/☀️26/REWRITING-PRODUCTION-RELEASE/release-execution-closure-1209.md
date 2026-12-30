# Release execution and disk-recovery closure

Run `20261229T113411565Z-59439-ckb45t` inferred 1,041 projects and verified a plan of 31 tasks from `sha256:b09b062d44e5e9fccd906f3ceed81290436562b3dd3fe6ec1c415a9f10790bb3`. Original execution then refused an out-of-root resolved `vitest/config` path. Its importer chain led from the compiler budget store through disk recovery and the stage sweeper into the full stage command runner. The run exited 1 before it produced the Vite artifact. The terminal comparison also recorded 189 live changes after capture, starting with `Cargo.lock`, so the next run requires a fresh snapshot.

The sweeper needs the schema-owned overlay label and path hash. Both the sweeper and stage runner now import the pure stage identity module. The stage runner still exposes its existing naming API. The sealed authorizer and its installed-package policy were left untouched. [External package audit](vitest-external-authority-audit.md)

The import regression reproduced the unwanted dependency in `20261229T121203303Z-64564-yayjzv` and passed with the repository tokenizer and TypeScript's independent scanner in `20261229T121227491Z-67682-4ax4u7`. The existing Python oracle agreed on stage naming and the typed path bounds passed in `20261229T121301814Z-72098-rb3r6o` (44 assertions). An actual installed-mode capture of the compiler budget store closed over 4,933 files and contained neither the stage runner nor the Vitest adapter in `20261229T121301979Z-72099-k6wkvj`.

The workspace cleaner completed successfully. A subsequent official disk sample measured 27,623,632,896 bytes free, above the documented compiler-image funding floor. This is measured space outside the compiler image.

The complete stage-sweep suite and the new dependency regression passed together in `20261229T121610080Z-93620-epbgto` with 37 tests and 183 assertions. A later source preflight also recovered the separate Backbone archive-event schema. [Schema recovery](archive-event-schema-recovery.md)
