# Cross-Platform Release Source Provenance

The platform verifier previously hashed selected physical files and the snapshot rows in separate passes. A forged selection could name an additional file inside the held checkout that was absent from those rows. This reproduced with the ticket's source verifier, without altering any issued snapshot.

The common verifier now streams the inventory once, binding each selected direct physical file to three matching hashes from the expected roster, sealed rows, and actual bytes. It refuses selections absent from the inventory, repeated file rows, changed row digests, and symlinked physical members. Both the initial release roster verifier and Linux/Windows build callers use the same check. The stronger check reproduced the original byte-identical verified build receipt for all 860 inputs of the completed 6eb4 release.

The `verify-platform-source-cases.py` driver passed one exact source case and four refusal cases. Console evidence is in `🗑️generated/routes/cross-source-verifier-green.log`. The Linux build verifier also checks the ELF64 little-endian AArch64 identity, a bounded program table with a loadable segment, and absence of an ELF interpreter before matching the frozen executable hash and the complete first-party Cargo start set.

## Registered short checkout placement

The release verifier had assumed that every sealed checkout lived under the repository's .cache/s directory. Both new macOS builds instead used a short same-device checkout root selected by the framework. Linux and Windows qualification now invoke the repository's checkout placement owner to validate that location before checking the selected source bytes. Seven cases exercised a correct source, four source-integrity refusals, a valid short placement, and a foreign short placement. A separate check matched the full digest and physical selected files of 6f1d. That cut later failed its Rust compilation because the sealed capacity request and admission APIs differed. [Placement cases](🗑️generated/routes/platform-short-base-cases.log) · [Physical source proof](🗑️generated/routes/6f1d-platform-short-base-verified.json)
