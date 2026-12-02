# Held-source descriptor materialization

The held-source build linked its component, then failed before transpilation during descriptor emission. `describeComponentModelV1` admits the linked wasm against `options.storage.backing.root` under its live native storage reservation and compiler writer custody. It passed the held source checkout as `repoRoot`, however, and descriptor validation incorrectly also required the reserved Cargo artifact directory to be inside that source checkout. The private run directory belongs to the separate storage root.

The component model now passes its reserved backing root through the component describe stage to descriptor emission as the artifact containment boundary. The held workspace remains the emitter working directory. Descriptor validation still requires a real non-symlink artifact directory inside the boundary and a regular non-symlink, bounded component inside that directory; storage custody and rechecks are retained. The change does not alter or recover the held build lane.

A registry test checks a reserved artifact outside a source checkout, rejection using the source checkout as the boundary, rejection of a different storage root, and the admitted component digest. It exercises validation of the boundary, not the native build or an end-to-end emitted descriptor. `repo test-file` was started for the registry suite and its result is recorded below.

`repo test-file` for `📇️registry/🧪️tests/✅️catalog-complete/🟦️.ts` passed: 1 file, 13 tests, exit 0, snapshot `sha256:498caa172735`. No native build or browser was run.
