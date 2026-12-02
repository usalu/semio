# Store Replay Post Extraction

The root workspace named the missing `semio-os-store-replay-post` package. The root lockfile already recorded the replay operation's dependency on that package and the package's two dependencies, `semio-framework-value` and `semio-framework-value-snapshot-projection`. The post module used only those two crates and the parent alias for the same framework retirement failure.

Added the declared package manifest, made that alias local to its source, and changed the replay operation to reexport the extracted package at its existing `native::post` surface. The parent test-only projection inspection is enabled through a `testkit` feature and a dev dependency. No lockfile was changed by this extraction.

The requested `repo tools exec --light cargo -- metadata --offline --locked --format-version 1 --no-deps --manifest-path C:/semio/Cargo.toml` passed after capacity admission. A second pinned Cargo metadata read independently found 663 packages and exactly the two expected dependencies. The focused original-work-action custody test was launched through `repo cargo`; its result is pending. Full dependency-resolution metadata is being checked separately because the no-dependencies command does not prove that the entire lockfile is current.
