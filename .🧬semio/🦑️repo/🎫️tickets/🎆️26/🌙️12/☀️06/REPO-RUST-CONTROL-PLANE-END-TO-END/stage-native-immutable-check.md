# Native Immutable Stage Check

`repo stage cargo <stage> -- check --frozen` now has a Rust path for the physically contained Stage manifest with an exact one-package dependency-free lock. The same route accepts the explicit `--locked --offline` pair. Stage determines the selected manifest from the held document and tree. The check inherits the existing canonical overlay, exclusive writer and declared Cargo store and configuration.

The Stage owner submits `check --frozen --manifest-path <absolute overlay manifest>` to registered nested Repo Cargo. The child starts from the original repository authority with the declared `SEMIO_LAND_OVERLAY_ROOT` source binding and its own run receipt. The parent retains its bounded cancellable capture. It checks the original Stage document, staged manifest, lock and physical overlay before starting the child, then rechecks those identities and the checkout sources before reporting success. This route uses the existing reporter and leaves both Cargo locks under their original owners.

## Verification

The actual current Stage crate passed all eight Rust tests in `20261217T024702945Z-52840-ismijn` under a 768 MB Repo grant. The existing physical workflow ran pinned offline Cargo in ticket scratch and exercised successful staged compiler execution, pre-launch cancellation, an overlay lock swap and refusal when the exact lock is absent or invalid. Assertions checked the absolute overlay manifest and preserved the original Stage document and both lockfiles. SQLite independently derived six immutable ingress decisions and five receipt outcomes in `20261217T024756708Z-54241-jh1c6z`.

The integrated archive check first typechecked live Stage and the full CLI library in `20261217T024905969Z-55949-9gtfof`. The two declared binary targets require the current installation API, so the ticket preflight now reconstructs live installation metadata against its authenticated q9 dependency inputs. The refreshed run `20261217T024958557Z-56918-8bmv7l` typechecked live Stage, the CLI library, `repo` and `repo-dispatch` successfully. This was a metadata preflight with retained dependency archives.

## Installed Qualification

The managed tool reported a dangling Dependencies-backed package link in `20261217T023935717Z-47278-g7hhhp`. The missing path was `.cache/b/d/m/j/82816453106c24a5663a/w/125/node_modules`. The same lookup had blocked both `@semio-tech/process` and `@iarna/toml`; the observed failure was missing storage custody. Repo's existing sealed capacity gate could still admit the isolated source proof. The public installed invocation of the new compiler path remains a qualification step for the rebuilt binary and its authoritatively provisioned compiler and dependency stores. [Earlier Stage coverage](native-stage-coverage.md)
