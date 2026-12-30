# DWG native verifier workspace admission

The finite release preflight reported a stale lockfile for the standalone DWG workspace. The independent TOML audit in `20261228T013952892Z-86067-ahzubm` found one package that declares this workspace but was missing from its member list, `semio-s-artifact-stdio-dwg-editor-panels`. The hub lock already included that package after its separate successful refresh.

The standalone workspace now explicitly lists the panel crate. The Iarna TOML audit in `20261228T014019295Z-87479-nbge9x` followed each package's workspace link and confirmed all 44 owned manifests are listed. The managed standalone lock refresh is `20261228T014006539Z-86759-n36pe1`; it waits behind the main release and has not produced a result. The change addresses the workspace used for focused native fixture and geometry verification. It does not establish that the package compiled or that the verifier ran.

The managed standalone refresh was subsequently admitted and exited 0, adding exactly the DWG panel package while preserving the other current dependencies. The native browser fixture verifier remains pending.

Run `20261228T023416299Z-31654-1mj83j` confirmed independent TOML parser agreement on the refreshed lock, the editor's reference to the canonical panel package, the panel's 11 locked dependencies, and 44 standalone workspace members.
