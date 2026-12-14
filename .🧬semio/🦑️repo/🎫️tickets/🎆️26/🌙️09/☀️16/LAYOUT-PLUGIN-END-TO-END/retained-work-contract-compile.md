# Retained Work Contract Compile

The Editor run `20261212T100933152Z-39155-xosz1f` failed because retained-work names `ArtifactInstanceOperationOwnerHandle` from the tool contract without a direct Cargo dependency. Existing app and view dependencies use the type privately and provide no reachable public alias. Declared the existing owning crate directly and added its lockfile edge; the owner type and work behavior remain unchanged.

The root, Layout artifact, Layout bridge, Hub and fixture-sweep locks record the same edge. Other consumer locks remain for their own Cargo preparation. Focused `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --locked -p semio-plugin-retained-work --lib` passed (exit 0; run `20261212T101354278Z-44854-hy3s2i`) with an existing unused import warning.
