# Resident Client Machine-State Repair

Managed installer capture 69a4cc7d75aa reported five E0433 diagnostics in the resident client: both endpoint identity and revision owners used machine_state without importing or depending on it. The client now depends on the existing semio-framework-process-machine-state package and imports it in both modules. The one corresponding Cargo.lock dependency edge was added. Existing normalization and physical state routing remain owned by the shared package.

The neutral TOML/source SQLite law was red in 20261220T215346162Z-77818-50kg8t and green in 20261220T215403928Z-78507-kwencj. Pinned nightly rustfmt parsed both files and the path dependency exists in 20261220T215425665Z-79314-deobna. Native installer compilation remains pending the coordinated successor; a separate serve-command diagnostic has another owner.
