# Editor Laws Fixture API

The final native `editor_laws` build failed on two stale test-only calls. Its raw shell `Event::UiIntent` now supplies `origin: None`, matching the unauthenticated direct event the fixture actually submits. Its archive fixture keeps the `ArtifactEnvelope` terminal wrapper, borrows its owner view through `Deref` for serialization, and invokes the wrapper's existing `retire_unadopted` method. The nested snapshot and document owners still use the real retirement path.

Only `✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs` changed. The coordinator owns the warm host test rerun; the compiler and test result remain pending.
