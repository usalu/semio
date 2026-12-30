# Vite source custody

The component run cut is a managed checkout snapshot, not a Rust-only copy. Its declared closure roots include `🧰️framework`, `🌎️hub`, `✏️s`, root manifests and build configuration; it excludes runtime/cache/generated roots and represents `node_modules` as links under its policy. Cargo lock settlement is specific to the component capture. The retained snapshot verifier checks its own captured rows and exact held identity; this does not establish that a later live browser build read those same bytes.

The distribution path resolves contribution, browser entry and Vite config against the live workspace. `linkDistributionEntry` reads live authored modules and reports only module count and unresolved problems; its external and asset exclusions mean it is not a complete Vite Source inventory or hash proof. `buildViteArtifact` reads the config for its compiler-state key, runs Vite against the live root, and rechecks artifact input groups and the supplied browser group before publication. The local-site browser group’s held model proof rechecks selected component source provenance against the frozen cut and live component model; it does not cover the complete renderer, Vite config, plugin, CSS and asset reads.

Existing useful ports are the retained checkout snapshot and its row verifier, the component model provenance recheck, and Vite’s `additionalInputs`/`beforePublish` hooks. None is connected to a complete actual Vite Source/provider roster, and a pre-publication recheck alone is not an atomic source freeze. A safe handoff needs a complete declared browser Source closure and matching dependency-generation custody, or a Vite build against the retained cut with its required generated products and provider links properly admitted. No product changes or build were made.

## Configuration checked at artifact commit

The Vite build now samples the actual config bytes for the build and
rechecks them at child launch, before artifact staging, and at the existing
artifact publisher's before-commit boundary. The repository artifact
destination forwards the callback into its actual physical publication
owner. A mutation during the build or while the output was being staged
refuses publication. The check covers the selected config file and does not
establish custody of the complete Vite import, asset or provider closure.

The actual Vite build-function tests went red for a changed config which
previously reached publication. Four focused candidate tests passed, with
40 assertions including independent SQLite evaluation of the neutral config
vectors. In the actual directory-backed publication fixture a refusing
before-commit callback retained the prior payload and receipt, checked by
independent filesystem and SHA-256 observations.
