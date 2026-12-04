ready to land: /Users/ueli/semio-wave-sp/1203/V1/stage (gate check pending, train checks; tests and typecheck NOT run by the lane, load 80-115, overlay boot waited 45 min on capacity). Land after U1,U3.

# V1: all-input Vite startup receipt (wave 11 theme 11)

Staged:
- New `⚡️caching/🌐️vite/📥️inputs/🔬️census/🟦️.ts` (+ `🧬️schema/🔣️.json`): `censusViteArtifactInputsV1` validates every roster member through the real `withRepositoryArtifactGroupV1` (owner, manifest, file inventory, digests), one member at a time, so one pass reports all; row = path, owner, state ready|missing|rejected, producer target, output digest (sha256 over validated file digests), reason. `preflightViteArtifactInputsV1`: census, one typed bilingual refusal (`caching.vite.inputs-incomplete`) naming all missing members when no producer can be scheduled, else schedules the producers, re-census, `caching.vite.inputs-produced-incomplete` if any still fails. Cancellation aborts, never reported as a rejection. Clean roster: no effects.
- New `📥️inputs/🏭️producers/🟦️.ts`: `repo run <target>` per missing producer under the admitted invocation (same primitive as activatePlaygroundRuntime), no store held while producing.
- `⚡️caching/🌐️vite/🟦️.ts` `serveViteCommandV1` runs the preflight before opening any store; `🌐️service` plumbs `artifactProducers`.
- OS: `frameworkOsViteArtifactProducersV1` (engine `<package>:wasm`, fonts from the produced-outputs producer `semio-os-infinite:fonts`); `♻️activation/🌐️serve` passes it with the identical selection as the inputs.
- 3 catalog messages en/de in `⚡️caching/📖️texts/🔣️.json`.
- Tests: `🔬️census/🧪️tests` (real private products store: all four missing in one report, both languages, 2 of 4 published then exactly the 2 missing targets scheduled, digest vs independent node sha256, Ajv + SQLite roster, wrong owner, clean pass, cancellation); `📥️artifacts/🧪️tests/🏭️producers` (Python oracle recomputes engine dirs by sha256 of source owner and targets; AST test that serve hands producers of the same selection).

Not proven: nothing ran (no bun test, no typecheck). Risks for the train: census test may exceed the 15 s `vite` suite budget like the readiness test (16.7 s); digest key name `fixture.bin` assumed from fileDigests keys.
Gap: output integrity is proven; producer input identity (source/toolchain task key) is not compared, only owner and bytes. Only `serveViteCommandV1` is wired, not `serveVite` or the build path.
Overlay `~/.l/3f08/boot-V1` and bun pid 45932 (my boot) left running.
