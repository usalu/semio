ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-1 (gate check pending (train); SUPERSEDES H146 stage-offload (land this instead of it): per-file tool needs for the test offload, 18 files, built on H146's staged files; proof: see table)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-2 (gate check pending (train); land after stage-1 and after H144 stage-2 (it replaces H144 stage-2's doctor probes file): image-growth test split into its own file with declared needs, shared doctor test support)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-3 (gate check pending (train); node-native-typescript walks the checkout instead of the git index)

# Result H159 (chunk 4, third lane)

Scripts: T/🧰️scripts/H159 (make-proof-1.py, make-proof-2.py, offload.ts, run.sh, retry.sh, build-stage.py, apply-*.py). Raw data: W/🗑️generated/H159 (delete at the end). Proof folders `proof` and `proof2` under T/🧰️scripts/H159 are deleted at the end; none of my proof copies was ever placed in the source tree.

## 1. Per-file tool needs (stage-1, stage-2)
Design, schema-first (policy 🔬️test-file/🔣️.json `needs`, closed schema in 🧬️schema):
- `needs.files[]`: a test file (root-relative path) declares `managed` tools (ids of the repository tool setup, e.g. `cargo-nextest`, `rust`, `go`, `bazel`), `system` tools (looked up and run, never provisioned: `hdiutil`, `cc`) and `conditions` (declared machine conditions: `case-sensitive-file-system`, `volume-headroom` with a reference into a checkout JSON plus extra GiB). `system` and `conditions` carry the platforms they apply to; a need that does not apply on this platform is unmet, never guessed.
- Worker (checkout-test 👷️worker): after the revision and file-digest checks, a request that carries `needs` is evaluated by the machine itself (`ensureTestFileNeedsV1` with `repo tools verify <id>`; a missing managed tool is provisioned through the repo's own tool setup `repo tools setup toolchains <ids>` and verified again). A machine that still lacks something answers with a typed bilingual `Unmet` document (new schema definition, closed, nothing runs: `answer` on the begin result, one line in the worker main). It is not a scheduler refusal, so the worker is not put into the refusal cool-down that H146 found to starve the pool.
- Requester (🔌️client): `unmet` answers move on to the next Ready machine (the claim still selects only machines that verifiably have the needs); a machine that was too busy to answer is asked again, never counted as lacking; when every asked machine lacks them the outcome is `unmet` (typed, with the needs and the last machine).
- Remote port: `unmet` becomes the typed local reason `no-capable-worker` (attempted).
- Runner: the needs are checked once per file and run on this machine as well (same evaluator, provisioning included). Met: the file runs here and its row says so plainly and why (`ranHere`: the reason and detail of the failed remote attempt, rendered "ran HERE (not on a worker): <reason>" / "lief HIER (nicht auf einem Worker): <reason>"). Unmet: nothing runs; the row is `skipped` (which the totals already print as "SKIPPED (not passed)") with the typed `unverified` needs, rendered "NOT VERIFIED (no capable worker)  <file> (<suite>): managed tool cargo-nextest, ..." / "NICHT VERIFIZIERT (kein fähiger Worker) ...", plus a notice in both languages. No new row or result status, so the verdict aggregator and the land gates are untouched; a not-verified file never counts as passed.
- Declared: nextest-configuration (`cargo-nextest`), 🔍️discovery/🕸️runtime tests (`rust`), executable-owners (`go`), and the new image-growth test (`hdiutil` + condition `dependency-image-headroom`: the dependency partition need of the budget policy plus 10 GiB, replacing H144's `test.skipIf` that made the test a silent pass).
- stage-2: the real-hdiutil storage-grow test moved out of the probes file into 🩺️doctor/🧪️tests/💽️storage-grow-image (the helpers shared by both files live in 🧰️support next to them; the unused imports are gone). Off macOS or on a host without the room the file is not run: "not verified", never a pass.
- Limit: the needs are evaluated by `repo test-file` and its offload. The suite runner (`repo test <project>`) does not evaluate them yet; that file would simply run (and fail) there on a machine without hdiutil. A follow-up should call the same evaluator from the suite runner (not started).

Tests, deterministic with fake machines (the fixture already runs the real worker over an in-memory content store and a fake scheduler): 🧰️needs tests (8: policy schema under the in-repo validator and Ajv with 7 mutations, declared names exist in the tool table, ensure with fake ports for present/provision/stuck/throwing setup/system/condition/platform/unknown names, real machine ports without a repo binary, rendering in both languages), checkout-test tests (+2: only a machine that has the needs claims the file, all lacking = typed `unmet`, busy machine asked again, no needs = never checked; Unmet and Request schema under both validators), remote tests (+2: needs travel with the request, `no-capable-worker`; runner marks a file not verified in German and English, provisions once per file per run).

## 2. Proofs on workers (proof overlay in the ticket folder)
See table "Proof status" at the end (filled from W/🗑️generated/H159/proof-*.jsonl).

## 3. Not done (reasons)
| file | verdict | cause |
|---|---|---|
| 🧪️tests/✂️node-native-typescript | env fixed (stage-3), proof see table | the first law enumerated config files through `git ls-files` (no index on a worker or in the land overlay); now a directory walk that skips the ignored directories by name |
| pinned-publication, native, watch, parsers, runtime/tests (7 fails), verifier | not done | no budget left after the capability work; causes unchanged from H144's table (runtime/tests now declares `rust`) |
| 🧪️tests/🎛️dashboard-control | not done (1 left) | `ordinary build entry launches native dashboard commands...` asserts on the statement order of `runOwnedBuildInLeasesV1`; `ensureBuildEnvironmentV1` is no longer a statement of that callback (findIndex -1); the product moved, the test needs a product read |
| remaining untriaged files of chunk-4.txt | not done | not reached |

## 4. README pin of stage-4 (not done)
Finding: the approval (currentPreimage sha256/size of 🧪️test/README.md in the approval asset, the taxonomy `currentSourceRevisions`, the snapshot fixture) is consumed by `semanticExactOwnedFileCurrentPreimageAuthority`, which compares the whole-file digest of the file the owner-leaf relocation will move. That is a relocation precondition (exact bytes), not a content law about the README; every peer edit therefore invalidates it by construction. Two clean ways, both larger than the budget left: (a) perform the owner-leaf relocation of that README (🧪️test/README.md to its 📃️readme leaf) so no current-source approval remains for a file that peers edit; (b) change the approval to name the reviewed markdown sections (heading + digest of the section bytes) and let the relocation law require only those sections unchanged, with the full-file digest recorded at plan time instead of in the committed approval. H144's `regen-readme-approval.py` stays the stopgap at landing time.

## Proof status (worker runs through the proof overlay; stopped at Addendum 4, no slot was taken for later batches; all proof folders deleted)
| proof | worker | result |
|---|---|---|
| checkout-test tests incl. my 2 new (stage-1) | g1-m02 | 26 pass |
| checkout-test scheduler end-to-end (stage-1) | worker | 1 pass |
| 🧰️needs tests (stage-1) | g1-m11 | 7 pass; 1 fail = "every declared file exists", which can only pass after stage-2 landed (the new image-growth file) |
| test-file remote tests incl. my 2 new (stage-1) | g1-m13 | NOT proved: overlay-only `catalog-conflict:test-file` (a live module outside my proof set binds the live test-file text catalog next to the staged one); the two new tests were not run |
| generation-protocol with H144's staged fixture (stage-2) | g1-m10 | 49 pass (the python oracle test included) |
| image-growth test (stage-2, real hdiutil) | g1-m11 | 1 pass |
| doctor probes after the split (stage-2) | g1-m10 | 24 pass, 1 fail: `storage-images` real-hdiutil test (1 s); not re-run, probably worker image contention, unproven |
| implementation-edit, go-layout, graph-release, resolved-boundary / construction (CLAUDE.md symlink), node-native-typescript (stage-3) | | NOT proved: flat proof copies lack the relative file reads of the tests (ENOENT / missing sibling); a symlink-mirror overlay (make-proof-m.py) was built but its batch was cut by Addendum 4 (first two cases ran: still import errors in the mirror) |
| startup 16-module, relative-closure | | not provable by overlay (the test loads the live door / reads the live root); unchanged |
