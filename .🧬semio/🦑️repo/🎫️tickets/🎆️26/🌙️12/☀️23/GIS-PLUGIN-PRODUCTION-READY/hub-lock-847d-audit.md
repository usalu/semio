# Hub lock reconciliation

Against managed capture `847d65bab3ca`, added the manifest-declared lowpoly transform dependency on its engine and removed media ingress serde_json from this Hub lock resolution, where the current manifest declares it only as a dev dependency. No package rows or versions were changed. TOML parsing confirms all 5,293 keyed package records and lockfile metadata equal the managed refresh; the existing order of two unrelated package blocks is preserved. No Cargo build was run.
