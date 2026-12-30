# Browser release graph audit

The managed release graph currently selects the production component targets for the full runtime closure. The distribution build reads the shared browser product modules and checks the receipt's runtime identity and profile. Alternate components deliberately share that identity. The receipt contract contains source and provenance digests but no Cargo package name, so it cannot distinguish the declared alternate package from a production component by identity alone. The Vite configuration rejects explicit source-cut products for builds; its cut channel, session root and demand handling are currently serve-oriented.

A complete implementation needs an authenticated cut-specific build command, exact selected-package provenance, cut-specific session and browser module products, materialization and distribution access to those products, and graph dependencies/cache identities that cover the alternate declarations and their sources. Merely replacing graph dependencies or removing the Vite guard would allow mismatched modules or sessions.

The ordinary graph route builds the full production components. SEMIO_STATIC_SITE=1 changes Vite asset naming, flow delivery and component compression, so it is a plausible larger fallback, but no successful current build or browser validation establishes it as working. The generated release target now includes this environment variable as a cache input so the static and ordinary builds cannot share a graph cache entry.

Verification: the focused graph cache test was submitted via repo test-file, remained queued for more than two minutes, and was cancelled without a result. No browser release or alternate-package build was completed.

## Catalog path and existing publication

The repository-managed producer is `@semio-tech/s-dev-composition:generate`, publishing `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`. The generated session target depends on that producer and passes its output as `SEMIO_PLUGIN_CATALOG`. The currently published playground catalog has six entries and no DWG variant; its diagnostics report both stdio and stdio-cad as stale-channel (descriptor channel 25, host channel 27). Generation depends on the channel-version descriptor check, and may refuse until descriptors are current. No fresh catalog or session has been produced in this audit.

## Descriptor refresh

The repository-owned scoped route is `repo run workspace:components --configuration=prototype -- describe stdio stdio-cad --profile prototype`. Its plan selects those production component packages and their Cargo dependencies, and the workspace target also orders descriptor-emitter, transpiler, browser support and Stdio composition-preparation prerequisites. It does not substitute the DWG alternate declarations. Semantic pairs are emitted from built bytes and validated; no signing or credential interaction is present in the inspected emission path.

The generated catalog's recorded diagnostics currently include 70 stale-channel entries and three invalid descriptors. The catalog generate target invokes a workspace-wide published-descriptor channel check, not a check restricted to the two requested plugins, so refreshing just these two cannot resolve all observed stale descriptors. The counts describe the existing publication, not a fresh census.

## Alternate distribution owner admission

Production session selection now resolves the source-declared variant plugins through the existing exact playground and alternate Cargo source admission. Every selected alternate must appear in the session with the production role and installation directory. The resulting distribution plan names the alternate crate path, so the existing artifact-copy contract requires that alternate crate's browser owner marker; a production marker is refused. Aliases resolve through their canonical playground. A focused test compares owner paths with SQLite and exercises rejection of a production marker and acceptance of the alternate marker.

This closes distribution owner selection only. The inferred release graph still produces production packages, while the Vite build currently reads shared products and has no authenticated held-cut build route. Consequently declared alternate releases fail closed unless matching alternate products have been staged; this is not a finished production build path. A finite cut release must carry held source-cut authority, prepare the full closure and session, hold renderer and component products, bind Vite and distribution paths to that cut, and model the new inputs in the graph.

The focused repo test-file and repo typecheck both timed out after 300 seconds without a result. TypeScript transpileModule found no syntax diagnostics in the four edited TypeScript files; this is not a typecheck or runtime test.

## Cut-bound production paths

Production browser sources now project component modules, browser support, fonts and canvas from one exact source-cut product identity when supplied. Vite passes the workspace and its channel-derived identity to the artifact copier; the existing build-only cut guard remains, and no finite source-cut release entry has been enabled. A fixture-backed SQLite test covers distinct cut roots, malformed identities and noncanonical roots, and exercises channel execution-root mismatch. The path helper projects data only; the channel and held proof remain responsible for custody.

The held preparation currently compiles the boot closure, stages a session and enters a continuous child serve with a demand channel; a finite release must complete the full selected closure and retain its artifacts throughout the Vite child, authorize a release-specific Original and channel, and isolate the output identity before the guard can safely be lifted. The repo test-file call timed out after 300 seconds without a result; the local repo typecheck was still waiting at the time of this report. TypeScript transpilation reported no syntax diagnostics, but does not check types or runtime behavior.

## Held continuation investigation

The repository request schema admitted release source cuts only for the signed Layout fixture. The two DWG React prototype variants now have explicit admission through the root request, renderer and emitter policies. The prepared playground path builds the boot closure, issues the held overlay child using the admitted playground argv and serves with a demand channel; it does not dispatch a finite Vite build. The Vite build producer requires a build Original, so the existing serve Original cannot authorize it. A finite path must add a schema-admitted build request and child dispatch, build the full session closure, retain session and component artifact leases and cut-qualified output, and adapt Vite build authority together. The existing stand-alone build guard remains.

A tentative uncalled held-input helper and its roster fixture were removed after review because no authorized finite consumer existed. The cut-bound path projection remains on the production copier path. The coordinator ran its two tests through the repo-registered Bun fallback in run `20261226T233604627Z-34996-ts65hr` successfully (the same run also covered the subsequently removed roster test). The repo test-file and local typecheck MCP calls each timed out after 300 seconds. No cut-bound release artifacts were produced by this work.

The held preparation verifier now uses the entire declared alternate package list in the same order as the prepared component producer. Before the fix the DWG test rejected both expected alternate packages because the verifier expected the full Stdio packages. The regression and the surrounding request, renderer and emitter suites passed in run 20261226T234125419Z-60247-546vtv. The exact alternate owner and static build-cache checks passed in run 20261226T233634128Z-37747-n8dwqx. The prototype launch remains queued for memory, and release dispatch is still pending.
