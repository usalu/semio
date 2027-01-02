# `provenanceSha256` is not reproducible (2 January 2027)

`componentProvenanceDigestsV1` promises that equal sources and outputs give equal digests, free of time and of the machine's layout. For `sourceTreeDigest` that holds in everything looked at. For `provenanceSha256` it does not: two normal builds of the same source can differ.

`NB` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`

## Cause 1: the place of the checkout

- `NB/🟦️.ts:1205-1230` looks for `Cargo.toml`, `.cargo/config(.toml)`, `rust-toolchain(.toml)` and `Cargo.lock` in every folder from the working directory and each manifest up to `/`, and records absent files too.
- `NB/🧾️receipt/🟦️.ts:134` keeps all of them; `:152` hashes them into one leaf.
- `NB/🧾️receipt/🟦️.ts:87-90` shortens only paths below the four roots. Every other path stays absolute, and a path below the home keeps its depth.

For a carried build this weighs more: the source lies in `<worker checkout>/.cache/f/w/0/t`, so the worker's own `Cargo.toml` and its digest enter the value.

## Cause 2: clock and process id

- `NB/📥️resources/🧮️compiler/🦀️.rs:98-112`: a procedural macro that records what it reads writes `semio-compiler-resources/<ms>-<pid>-<n>/observation.json`, with times and absolute paths inside, and registers that file as an input of the compile.
- `NB/🧾️receipt/🟦️.ts:157` hashes it, name and content, like a source.

The unit cache already knows this (`compilerWrittenV1`, `canonicalDepInfoV1` in `🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts`) and removes the row from what it shares. The digest does not.

## Evidence

Read in the lines above. Computed with an independent Python model that reproduces the digests recorded in the repository's own fixture; the inputs were made up, no real build was compared:

| Case | sourceTreeDigest | provenanceSha256 |
|---|---|---|
| normal build | same | A |
| same source, other folder | same | B |
| carried lane | same | C |
| carried lane, worker's `Cargo.toml` edited | same | D |
| normal build with a recording macro, two runs | same | E, then F |

The test "independent of checkout location" in `🏷️component-receipt/🧪️tests/🟦️.ts` stays green because its input has no ancestor probes and no observation file.

## Proposed mend

1. Leave rows whose path the compile wrote itself out of the unit leaf, by the one rule the unit cache uses. What the macro read stays covered: each file it read is registered as an input of its own.
2. Keep in the invocation leaf only probes inside the repository or the Cargo home. Hold configuration found above the repository as content without its place, or refuse it for a shipped build.
3. Make the same change in the Rust twin (`🏃️process/🦀️cargo/🛤️native/🧾️receipts/🦀️.rs:317-327`) and in the Python models.

## Tests it needs

- the same made-up build in two folders of different depth, with probes: equal digests
- two runs whose observation files differ: equal digests
- a changed file that a macro read: another digest
- a configuration file above the repository: the behaviour chosen in point 2
- TypeScript, Rust and Python agree on all of these
- one real component built twice, in two folders on one machine

## Cost

- Every recorded `provenanceSha256` changes once; fixtures and receipts are made anew.
- With the first choice of point 2 the place of an outer configuration is no longer stated; with the second, a build below a foreign configuration is refused.
- Equality between operating systems is still not promised: units for the building machine and their file names differ. Whether artifact bytes are equal between two folders on one machine is unknown; the last test would show it.
