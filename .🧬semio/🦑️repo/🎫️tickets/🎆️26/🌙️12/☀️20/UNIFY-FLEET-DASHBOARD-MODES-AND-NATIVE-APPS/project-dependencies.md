# Dashboard project dependencies

The console reports direct edges between exact catalog project identifiers. It reads workspace Cargo.lock entries and maps local crates through Cargo.toml, reads project descriptor dependencies and declared target prerequisites, maps JavaScript package declarations to unambiguous workspace identities, and reads Go requirements between modules named by go.work. Published neutral graph edges also contribute when both project names and roots match the catalog. Isolated projects remain visible, and cycles retain their original edges.

The reader performs bounded filesystem reads, caches its projection for 30 seconds, and runs without a build or network request. Cargo dependency references that resolve to an external package or multiple packages are omitted. JavaScript path dependencies must resolve within the checkout and to a single manifest. Each row reports its edge provenance.

The independent Python fixture checker reproduced the expected cycle, isolates, and sources. A read of the actual Cargo manifests and lockfile identified 1,410 uniquely mapped workspace entries and 17,021 candidate local edges before restricting them to dashboard project IDs.

The worker presence scanner now rotates among top-level checkout branches with bounded queues. The synthetic regression covers a nested sibling of a wide subtree. A read-only local run observed 964 projects, including 275 under the framework tree. The check did not publish presence or initiate fleet restarts.
