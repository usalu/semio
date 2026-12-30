# Retained Layout distribution route

The live OS distribution script accepts exactly `build <variant> react <prototype|release>` plus separate named operations. It now rejects both flags carried by the release wrapper. Its `compile` operation accepts no arguments and emits a bounded receipt for the shared default-variant distribution, so it does not supply the pinned standalone Layout site. The registered `repo dev browser-build` operation takes a variant and mode. The repository's named retained Layout release route `dev playground layout react release --signed-layout-fixture --source-cut=<digest>` activates a signed test fixture, a different release target.

The retained host cut `8db198a1df0c` still has the previous standalone build. Executing that file directly from the live root introduces an incorrect source-root calculation because it takes the relative path from the invoking workspace to the frozen script's own directory, then resolves that relative path inside the build overlay. The ticket-owned caller can use the live owner APIs with the explicit dev path under the held overlay.

- Repo `🎛️commands/🛠️dev/📸️cut/🟦️.ts` exposes `withRetainedSourceCutPreparationOverlayV1` and `playgroundChildEnvironmentV1`.
- Registry `🎮️playground/🧭️session/👓️reading/🟦️.ts` exposes `readPinnedPlaygroundSessionV1` and returns the request, exact per-artifact digests, and projection. The differently scoped frozen `readBuildCutPlaygroundSessionV1` is absent from the live reader.
- Repo `⚡️caching/🌐️vite/🟦️.ts` supports `buildViteArtifact` with `runtime: "node"`, native Vite config loading, and expected artifact digests. The Node path preserves the 2560 MiB V8 heap budget.
- Live owner scripts still expose project catalogue `generate` and framework registry `session layout`; the latter is declared through the lazy script router.

The source inspection ran in `20261227T115714648Z-30886-zesd03`, `20261227T115758326Z-33757-o66bte`, `20261227T115813318Z-34811-s8ffja`, and `20261227T115840864Z-36818-w7aetc`. The held host and current release publish remained active. No shared framework files or build stages were changed for this audit.

The root lock, root package declaration, Bun configuration, and Vite 7.3.7 package declaration were byte-identical between the live workspace and held host (`20261227T120543804Z-64605-lhvycg`).
