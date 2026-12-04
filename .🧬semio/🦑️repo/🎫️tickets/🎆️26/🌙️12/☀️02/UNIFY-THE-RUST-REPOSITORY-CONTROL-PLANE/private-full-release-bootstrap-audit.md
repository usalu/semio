# Private Full Release Bootstrap Audit

The full registered release route is `repo --repo "$W" --lang=en run repo-mcp:build:release`; it must execute under its normal issued invocation, source capture, Cargo and publication owners. A private Watch fixture is evidence for its own scoped dependency synchronization, not proof that the full release has passed its production admission or publication gates. No command in this audit changes the existing `exec.N5oxX` state.

## Source custody and links

The supplied checkout snapshot `.cache/s/824e1f982b8c` declares digest `824e1f982b8c762a3b09f7f1be614113ae6159d5741d6c825a0077ebe7bc6a5b`, 173,373 files, 316 links and 1,795,654,321 file bytes. Its `.snapshot.rows` records 315 `node_modules` links and one `.cfb3defcde0` link. All point at absolute paths in the original checkout. Their targets are not an independent installation or private ownership receipts: the dependency owner must publish its private bindings again. The unusual `.cfb3defcde0` points inside the original dependency generation and must be investigated as an input of the new cut, not silently represented as a valid private link. Two `node_modules` targets point directly into original checkout paths; these too require owner treatment. The other targets group into original dependency generations `8839e35c471e574f7d23` (170), `a1806829b71d992496b2` (135), `da63ccc96ce97e743615` (8), and `b7c7251c9b3b88cdd44e` (1 plus the unusual link).

The snapshot's authored closure schema does not include root `bun.lock`. A full private dependency owner therefore needs a separately authenticated matching lock, plus its other declared install inputs; do not identify the resulting workspace as the original immutable cut solely from this snapshot. The current live root lock has SHA-256 `c1232bc52267b3a1ea98f5fd38353d0023fd4672f9ad5ad51fd03975b31bab3f`; this observation alone does not establish that it matches the snapshot's time. Capture and verify the actual assembled workspace under its own production source owner after provisioning.

## Root and Original

Workspace discovery requires regular files `📋️project.json` and `package.json` in the same directory, with `package.json` declaring `workspaces` as an array or object. See `🧰️framework/🔨️modules/🏃️process/🧭️routing/🏠️workspace/🟦️.ts` and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧭️root/🟦️.ts`. Preserve the real authored markers, manifests, Cargo lock and configuration from the admitted source, and keep paths short enough for the 256-character deepest-path constraint.

The testing private-repository fixture accepts an explicitly supplied physical root strictly under an allowed private parent, and excludes the checkout and its ancestors. Set `SEMIO_PRIVATE_REPOSITORY_PARENT` to the new independent parent when using that fixture. Its `prepare` issues an Original via the normal bootstrap and opens requested partitions through an issued resource control; it also adopts toolchain and configuration identities. Its hardcoded 40 GiB host-free sizing pin is a test seam, not evidence that production capacity admission passed. A standalone public release must obtain its own actual issued invocation and storage admission. The fixture accepts `SEMIO_PRIVATE_REPOSITORY` as an already-created root; never point it at the unrelated existing machine state.

## Reproducible candidate route and limits

After assembling a separately verified complete physical checkout `W` and an independent new state directory `S`, a candidate public bootstrap is:

```sh
export SEMIO_MACHINE_STATE_DIRECTORY="$S"
export SEMIO_NATIVE_STORAGE_BACKEND=directory-partition
export SEMIO_RUNTIME_CACHE="$HOME/Library/Caches/semio/runtimes"
repo --repo "$W" --lang=en dependencies sync --scope .
repo --repo "$W" --lang=en run repo-mcp:build:release
```

Run the registered binary from the intended qualified installation and record its hash, selected source and generated release receipts. `--scope .` is an owner scope, not a project ID; this root-owner command was used successfully by the independently held Watch fixture. Its sufficiency for the full release has not been demonstrated, and other nested owners might be required; use the owner's actual diagnostics and synchronization selection rather than assuming `repo-mcp` is a valid scope. This is a proposed route, not a claim that either command passed on the full checkout. Real runtime availability, filesystem custody, path limits, dependency ownership and normal capacity gates remain to be checked.

At observation the enlarged `/Volumes/semio-exec-proof` had 28 GiB nominal size and approximately 16 GiB currently available (availability can change with other work). The snapshot retention policy contains a 20 GiB minimum-free setting; the precise effect depends on the selected capture path. Capacity is therefore a live prerequisite to measure, not a reason to bypass admission.
