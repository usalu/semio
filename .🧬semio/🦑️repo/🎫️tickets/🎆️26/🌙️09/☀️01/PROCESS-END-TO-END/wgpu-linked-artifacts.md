# WGPU linked artifact source

The frame worker now installs the shared linked-artifact source with actual live WGPU program identities, the typed media registry, local catalog host I/O, bounded folder reads, and the guest blob store. Temporary apps are excluded from live program selection and destroyed after a read. Retiring the source aborts in-flight reads. The plugin loader connects its linked-read owner to instance admission, retirement, and renderer publication.

The available peer implementations imported missing program-registry APIs and could not be restored unchanged. The local registry now exposes only admitted instances, with owner-checked removal. The common source forwards its request cancellation signal to kept-document operations. On-demand installation uses the existing worker plugin install door, which populates the typed media registry.

Verification through `repo tools exec --light bun -- test`:

- WGPU linked-read owner fixture: 6 passed, run `20261227T083512981Z-80791-5frg5n`.
- Shared linked-artifact source: 17 passed, run `20261227T083918867Z-89694-svivtd`.
- WGPU adapter neutral fixture and Ajv validation: 5 passed, run `20261227T084107695Z-93987-am5l1a`.
- Existing loader and turn-driver tests: 38 passed, run `20261227T084416235Z-705-e7beu7`. Expected fault diagnostics occur in the latter tests.

The adapter tests use controlled host I/O and actor handles; they do not prove a mounted browser/WASM execution or a configured filesystem folder service. Browser host request-signal propagation is a separately owned change. No full TypeScript build or native release was run here.

The WGPU dynamic-extension package entry also referenced a nonexistent prepared-extension type from a different source revision. It now re-exports the current source-owned record and admission types used by the public functions. The current WGPU source has no caller of the removed type. This corrects the named type surface without changing runtime behavior.
