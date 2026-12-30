# Forms XLSX IO owner

The Forms archive depended on the XLSX composer only to access decode_xlsx and encode_xlsx. The composer directly re-exports the existing base-io crate’s io module; switching the archive’s manifest and three source references to that crate selects the same function implementations and does not change codec bytes or behavior. The direct relative dependency resolves to the declared base-io Cargo package. Other Forms composer dependencies are separate owners and remain outside this edit.

The ticket-local Python tomllib source-ownership assertion failed before the edit (20261227T092208988Z-47616-0ykxxt) and passed afterward (20261227T092226164Z-48048-fkildm). Tree-sitter parsed both changed Rust files (20261227T092240046Z-48662-qct063). Existing native archive XLSX tests include the independent calamine reader, but were not run here; behavior execution, complete graph removal and coordinated lock refresh remain pending. No Cargo build or lockfile edit occurred.

Affected lock workspaces: ✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.toml and 🌎️hub/🧩️compositions/📋️forms/Cargo.toml. After all Forms dependency owners settle, each can use SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- update --workspace --offline --manifest-path <workspace>/Cargo.toml, subject to the coordinator’s active snapshot.


## Standalone tests-2 dependency

The remaining tests-2 composer edge was a dev dependency for the XLSX serializer unit test mounted by its mirror. The shared test already imports base-io following the archive change; its encode function is exactly the composer’s base-io re-export. Replaced only the tests-2 dev dependency with an explicit relative base-io path (20261227T094726107Z-26555-2pnf0s). A whole Forms Rust source search found no remaining composer-qualified imports (20261227T094742251Z-28089-bb2a7u). The Python tomllib and ownership check failed before the manifest edit (20261227T094717073Z-25310-nfr6ix) and passed after (20261227T094730128Z-26884-pnrux4). It proves source wiring, not execution or final lock graph; native tests and coordinated artifact lock refresh remain pending. No Cargo or lock edit was performed.
