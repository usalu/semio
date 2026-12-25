# 🔬️ Checking a change in minutes against a finished compiler lane (2026-12-24)

A release round is a full rebuild (~950 crates): the lane is named after the digest of all source files. These two ticket
scripts check a change against the libraries of a finished lane instead. Diagnosis only; nothing they produce goes into a build.

- `site/lane-type-check.py <scratch>`: metadata only (`--emit=metadata`), seconds to minutes. Type and borrow errors.
- `site/lane-test-build.py <scratch>`: real code generation and link of the component (8 parallel rustc), then run
  `semio-plugin-describe describe <wasm> --out <dir> --prepare-actor` on it: finds faults that only appear when the app is described.

Both need `<scratch>/meta-now.json` (`cargo metadata` of the hub workspace through `repo cargo`, see `site/lockq.sh`).

What to set at the top of each script: `LANE` (the lane folder), `OUT`, and the source tree the changed files come from
(`/private/tmp/l2/` there). `names` lists the changed packages; everything that depends on them inside the component's graph
and has a library in the lane is rebuilt.

Traps met: take each crate's features from the lane's `fingerprint/lib-*.json` (the metadata graph unifies test features);
pass both `.rlib` and `.rmeta` per dependency (the lane keeps metadata apart); compile procedural-macro users from a tree
that has the repository markers (`📋️build-owners.json`, `📋️project.json`, `package.json`); a patch dry run with `-t` on an
already applied patch silently reverses it.
