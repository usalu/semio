# Procedural standalone Cargo lock owner review

The live generation3d and foundation owner locks were inspected while release source capture was in progress; neither was modified.

- Generation3d's mode-generate and editor-commands manifests each declare the workspace path dependency `semio-framework-artifact-playbook-flow`, but their lock dependency lists omit it. The entire package record is also absent. Its manifest declares three normal path dependencies: `semio-framework-artifact-playbook-playbook`, `semio-framework-value`, and `semio-os-flow`; all three package records already exist in the generation3d lock. Its dev dependencies do not establish the transitive resolution output.
- The playbook-playbook manifest no longer declares `semio-os-flow`; both standalone locks still list it in that package's dependency list.
- The parent coordinator inspected the release preparation receipt and found that it selects `🌎️hub/Cargo.toml`, not either standalone owner. Remote lock preparation operates on the workspace selected by its request, so hub preparation does not establish freshness of these locks.
- The ordinary Cargo ingress checks staleness and, for the non-explicit refresh, runs offline Cargo metadata under its workspace lease. Its path-only policy refuses and restores if a new or changed registry/git pin appears; pruning unused registry/git records is allowed. A full `generate-lockfile` is not the appropriate bounded route because it can resolve unrelated versions.

After the immutable source capture has sealed, the owner-scoped routes are:

`repo cargo --store=shared --configuration=prototype -- metadata --offline --format-version=1 --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --no-deps`

`repo cargo --store=shared --configuration=prototype -- metadata --offline --format-version=1 --manifest-path ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.toml --no-deps`

Review the resulting lock changes for exact scope and verify with the scoped limits check. The tool capacity queue was already blocked by other requests when inspected; no refresh was started, and this review establishes no successful Cargo resolution or release validation.
