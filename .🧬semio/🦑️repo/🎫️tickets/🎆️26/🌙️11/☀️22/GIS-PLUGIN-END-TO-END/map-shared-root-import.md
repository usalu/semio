# Map shared root import failure

Remote mounted Map test run 20261220T201254508Z-47950-4gn6eb reported E0432 for SharedRootCursor and SharedTypedRoot in semio-framework-value-snapshot-projection, with 565 inputs reported live-equal. The visible summary does not identify the exact retained-clone rlib digest or actual remote materialization.

Projection has a direct dependency on semio-framework-value-retained-clone and reexports its retained_clone module. The genuine contract module declares the shared-root child and publicly exports both types, whose definitions exist in that child. Live and held 8d4766cf9b66 versions of contract root, shared-root owner and projection shared-root file matched byte for byte in 20261220T202038834Z-77003-4e0g4e. Separate read-only evidence 20261220T202100339Z-78302-k7o0v4 shows both crates emitted real artifacts in current signed held YTgwO3 across retries and were reached by current qf native. These observations do not establish which remote artifact caused E0432; cached artifact or materialization divergence remains unproven.

No unsupported import rewrite or synthetic type was added, and active builds were preserved. A decisive next step requires the worker result actual rlib/source closure and receipt comparison.
