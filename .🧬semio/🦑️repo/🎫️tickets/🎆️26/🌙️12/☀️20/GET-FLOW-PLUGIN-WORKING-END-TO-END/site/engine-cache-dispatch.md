# Engine selection, cache and dispatch

The inferred `build-flow-react` target includes the development contribution's `ownerRoot/**/*` in its action inputs. Flow's site JSON is inside that owner root, so a change to the declared engine list changes this source input. The separate runtime input hash also covers an explicitly supplied `SEMIO_SITE_ENGINES`. These are source-level findings; a fresh graph or full build was not run.

The Flow site target depends on `build-flow-react`, whose command calls the distribution script's `build flow react release` route. That route reads the site and applies the engine-selection helper before staging inputs and invoking Vite. The distribution script's separate `compile` route does not use this helper: it compiles the catalog's default variant and stages the full distribution engine set.

The compile route is called by `withDistributionPlanV1`, which is reached through the framework OS dev package's `distribution generate`, `distribution preview`, and `distribution check` commands. These source-level routes are separate from the Flow site's `build` route. The compiler was not changed; there is no evidence here that the scheduler substitutes its distribution-witness route for the Flow site producer.
