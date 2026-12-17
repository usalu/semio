# Retained Component Scheduler Cut

Retained descriptor emission uses `buildRepositoryCargoArtifacts` with the product source root and reaches the repository scheduler helper. Retained component and factory model production instead reach `runRepositoryComponentDriverRootedV1`, which previously selected and admitted the scheduler inside the same product-root Cargo input batch.

When a live retained scheduler scope is present, the component driver now checks its actual scheduler protocol and prepares it through the existing scheduler helper under that scheduler cut's own registry and configuration custody. It passes the resulting binary into the native driver and leaves the product Cargo batch, source root and provenance rooted in the original product cut. Without the scope, the original scheduler selection and batch path remain in use. A failed scheduler protocol check propagates rather than falling back.

The focused language-neutral fixture and SQLite oracle were red before the extracted owner function existed (`20261217T004125293Z-18925-m4nbxk`); the scheduler-cut and existing scheduler-pin tests passed three cases in `20261217T004425880Z-20615-wcuboe`. These test the extracted decision and existing pin, not a complete native build. A full live module import in `20261217T004223480Z-19459-br6k6z` was blocked by the separately missing process priority module imported by the remote execution sidecar. No Hub or native build was started.

The scheduler helper is also given the snapshot-only law for its independently held cut, as in the repository artifact route.
