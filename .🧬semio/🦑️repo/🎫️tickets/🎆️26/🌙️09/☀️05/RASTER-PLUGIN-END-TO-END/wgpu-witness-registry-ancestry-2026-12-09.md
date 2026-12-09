# WGPU Witness Registry Ancestry

Both retained renderer receipts bind source cut `158568dbe6c45a14dc10fee9adee7b3dfd1f4747c800ca577d327a249b8c1974` and the same publication. Their physical publication, compiler, transform, and output hashes match.

The producer uses `cargoProvenanceAncestorRootsV1` to omit registry source package ancestry while capturing each manifest. Runtime verification required all unit-manifest ancestry, including registry paths excluded by the producer. On lane `pd6cfba` that produced 843 missing keys. The verifier now uses the producer’s shared selection. It still checks every captured digest, including registry manifests.

Independent inspection of the retained observation found zero missing required ancestry keys under the shared selection, zero missing unit manifests, and no mismatches in invocation inputs, 8,522 retained source inputs, or 2,202 compiled artifacts. The existing producer/reader test now includes a registry unit and verifies that changing its manifest refuses currentness. The test-file dry run reports a 300-second suite including Cargo compilation; it was not run during the no-heavy-build investigation. Full witness validation and managed launch remain to be verified.
