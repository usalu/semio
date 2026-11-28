ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H179/stage-A — gate check pending (train). Land order: after H98 is not required (new member + preflight 🟦️.ts only); preflight 🟦️.ts is also the file H98's wiring will edit (not staged yet), land H179 first.

# H179: build graph laws (cycle, narrow outputs, preparation completeness) in `repo preflight`

Stage (1 changed file, 6 new): new member `🏗️build/🩺️preflight/🔁️graph-laws/` = `🟦️.ts`, `📖️texts/🔣️.json` (en+de), `🧬️schema/🔣️.json`, `🧫️fixtures/🔣️.json` (16 worlds), `🧪️tests/🟦️.ts`, `🧪️tests/🐍️oracle/🐍️.py`; changed `🩺️preflight/🟦️.ts` (base e0d05150…): runs the laws after host admission starts, prints the report to stderr, refuses on blocking findings; without a git work tree (workers) it prints a bilingual "skipped" note.

## What the laws do (from declared tables only: project.json, Cargo.toml recipes, nx.json namedInputs, git file list and git's ignore answer)
1. Cycle: edges = dependsOn (same project, project:target, ^target through implicitDependencies and Cargo path deps, object forms), output→input (visible output pattern intersects another target's input glob, negations and named inputs honoured, git-ignored outputs invisible, a name with an extension or tracked path is a file, other literal paths are folders), preparation (cargo-toolchain targets of the crate wait for its recipe; the recipe runs the target that has its command). Tarjan + shortest cycle per component; each edge printed with file and key.
2. Narrow outputs: output-overlaps-output, output-wraps-inputs, output-parent-of-source (errors), output-feeds-own-input (warning).
3. Preparation: script exists, command registered, target runs it, target declares outputs, fake executor must publish exactly them (mismatch fails by name).
4. Blocking = cycles always + errors in manifests changed in git status; other findings print as "known" (no allowlist, no ratchet).

## Puzzle cycle
Not reproducible from today's declarations: the real tables are acyclic (also with the independent oracle on the real edge list). Peers had half-added `[package.metadata.semio.preparation] graph-generate` to puzzle 2d/5d Cargo.toml (uncommitted); both are complete today (script registers it, target has outputs). Fixture 1 `puzzle-preparation-cycle` is the reconstructed shape (recipe waits for a generator target that is itself a cargo target and waits for the recipe); `puzzle-acyclic-after-fix` is the fix. Reconstructed, not recovered from history.

## Proof (worker g1-m15, proof overlay, slot taken and released)
- `🧪️tests/🟦️.ts`: 12 pass 0 fail (corpus vs expected, vs Python oracle (exhaustive glob witness search, own Tarjan), 40 seeded random graphs vs oracle, schema, reader, blocking scope, bilingual output, real tables via snapshot of files+ignore answers because workers have no git).
- Real tables on worker: 1620 projects, 26 recipes, 2340 edges, read 1.6 s + edges 0.24 s + laws 0.6 s (load-dependent). No cycle.
- Not run: typecheck of the stage, `repo land check`, the preflight wiring end to end (git work tree needed; coordinator forbidden), Windows paths.

## Today's offenders (real run)
Narrow outputs:
- overlap: `@semio-tech/repo-cli-go:build`, `@semio-tech/repo-client:build`, `repo-mcp:build` all declare `.🧬semio/🦑️repo/⚡️cache/🗃️bin/{mode}/repo` (all three go-build the same mcp main). BUILD-SYSTEM scope, NOT fixed: dropping outputs on repo-mcp (cache true) would restore nothing; right fix = one producer (repo-cli-go:build), the other two `dependsOn` it and their scripts stop building. Needs script changes + proof.
- parent-of-source: `@semio-tech/energy-model-rs:test-bestest-regenerate` (output folder 🖼️assets holds tracked files; narrow to the regenerated files) and `@semio-tech/stdio-plugin:native-codec-projection` (output glob `artifacts/*/📜️artifact-definition.json` matches tracked sources; owners: energy, stdio).
- warnings feed-own-input: `framework-plugin:child-group-pins`, `gis-gismap-js:build` (dist), `repo-workspace-go:generate-source-policy`, `repo-policy:verify-dependencies-freeze-write-baseline`. Fix = negated input for the output (`!…`); not staged because the sourceInputObservation/closure metadata of these generators needs a proof I could not run.
Preparation (14 × `preparation-result-undeclared`, all plugin/hub owned, outputs missing on the target that runs the recipe): `composition prepare` / `prepare-catalog-definition` of hub stdio (plugin catalog, media, bim, office, pdf, binary, mesh, image, cad, semio extensions, definition) plus `remodel-remodeling-rs` and `stdio-semio-rs` composition-prepare. Owners: declare the files the step writes as `outputs` of the target.
Unfixed in my scope: none were safe to fix blind (above).

## Not staged / follow-up
- `repo land` gate for manifests: expose `runGraphLawsV1(root,{scoped:true})`; wiring is a new LandGateIdV1 "graph-laws" in 🚉️land/🔬️gates/🟦️.ts + schema enum + texts, files contested by H124 stage-C, H169, H148: add after they land.
- Taxonomy admission of the new member name `🔁️graph-laws` unverified (same open point as H98).
- Kit: T/🧰️scripts/H179/ (make-proof.py, make-snapshot.py, run-proof.sh, real.test.ts); proof folder deleted.
