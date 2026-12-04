# Cargo Export Bootstrap Check

The live host-capacity importer no longer imports `cargoSubcommandV1`; it uses `repositoryCargoCommandV1` for both Cargo lineage and light resolution. The cargo-grant owner does not export the former name. This concurrent change resolved the observed missing-export error without an additional edit.

Validation: from the live workspace, `SEMIO_LANGUAGE=en repo tools exec --light python -- -B -c 'print("live-cli-ok")'` exited 0 and printed `live-cli-ok`.
