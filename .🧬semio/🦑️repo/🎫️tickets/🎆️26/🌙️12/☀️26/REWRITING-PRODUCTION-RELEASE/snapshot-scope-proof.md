# Rewriting release snapshot scope proof

A narrowed current-source verdict cannot be established from the available receipts for run `20261229T121723812Z-2779-6f621j`. Keep the existing release gate unchanged. A successful build, publication, output digest, or exact snapshot identity by itself does not prove that the output represents the current live source.

The run record identifies the release command and is still running. Its log records source snapshot `sha256:05d63b1a18439fb0d7c6e4c2a1ee5bdc294c49ea61290446d00f85aba73defa4` and says graph and execution read that snapshot. Graph planning had not completed at inspection, and no completed task/input plan or build output existed. The snapshot notice also reports 210 files changing during capture; a recorded digest alone does not establish a narrower source scope.

The native snapshot implementation establishes the following boundaries:

- `📸️snapshot/🧊️frozen/📋️used/🟦️.ts` derives operation scope for named tests, Cargo, and typecheck, but does not derive a scope for this generic `run` build.
- `📸️snapshot/🧊️frozen/🟦️.ts` documents that `snapshotWatchV1` judges `run` over the whole closure; its ledger records counts and limited changed examples, not an exhaustive changed-file proof.
- `📸️snapshot/🧾️terminal/🟦️.ts` binds a successful child test result to a held root snapshot, with validation specific to test-file/Cargo results. It is not a receipt for this build or its output.
- `📸️snapshot/🧊️frozen/🗺️extent/🟦️.ts` can project closed file or directory extents from a packed cut, but requires an independently justified selection. It does not prove that a selection covers this task.
- The project declaration `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json` includes named input globs, shared globals, a runtime digest, and dependency inputs. These declarations are cache inputs; the available run receipt does not bind an exhaustive resolved task graph, actual build reads and dynamic dependencies, input membership, toolchain and environment to the output. A graph assembled later from the live tree would not establish what the held build used, and a list of existing files alone would miss newly added matching files.

A safe narrower proof would need authoritative, exhaustive and snapshot-bound task and transitive dependency scope, including directory/glob membership and absence, graph construction inputs, runtime and external dependencies, and a successful build receipt binding that exact scope and snapshot to the verified output. It must compare the corresponding live membership and content consistently, including additions, and fail closed for unresolved or unsupported inputs. No such proof was available in the inspected run. Do not treat only the ledger examples, a manually selected directory, a later graph, or an output digest as a substitute.
