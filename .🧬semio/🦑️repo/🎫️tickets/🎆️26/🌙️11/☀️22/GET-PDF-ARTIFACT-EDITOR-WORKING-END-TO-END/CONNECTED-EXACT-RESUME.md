# Exact connected source resume

The ordinary connected `run` now holds the explicitly supplied managed snapshot via `withExistingCheckoutSnapshotV1` for the whole journey, and selects retained catalog verification while that hold is active. It keeps the existing release authority, producer observation, MCP/Hub publication matching, catalog publication, proof and browser checks. The no-source live route and `run-fresh` remain unchanged. The snapshot owner validates workspace, exact managed root and availability; an expired or foreign snapshot is refused. No compiler, host or browser was launched for this change.

The active run reported snapshot `/Users/ueli/.lv/o/3f08/c/b0164726da11`, full digest `b0164726da117a34b96f0bbcae7b65b3685c096d66aa562f00c76aae3ba26172`. If its holder ends, only use it while still physically retained and accepted by the managed snapshot owner. From the repository root, with the prior verified PDF proof and the current activation already in place:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
PDF_CONNECTED_SOURCE_ROOT=/Users/ueli/.lv/o/3f08/c/b0164726da11 \
PDF_CONNECTED_COMPONENT_PROOF="$PROOF" SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=sealed SEMIO_OFFLOAD=distribute \
repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run
```

Leave `PDF_CONNECTED_SNAPSHOT_SOURCES` unset; `run --auth-only` is incompatible with a retained source. This route verifies all producer outputs again and may rebuild; old artifacts or the source path alone are not proof of completion. It does not claim the PDF browser product and release source cut are identical.

The neutral fixture covers exact-root forwarding, retained catalog selection, held lifetime, failure, cancellation and foreign-source refusal, with an independent SQLite event-order oracle. Together with the catalog routing suite, 4 tests and 47 assertions passed (managed run `20261209T211210013Z-66519-k3by6o`). The actual retained cut and connected journey have not been retried by this change.
