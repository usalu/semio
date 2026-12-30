# Fenestration derive dependency

The held guest report wLM5eqv records E0433 in ReplaceFenestrationVertices EnergyNativeMutation derive because its generated code names ::semio_s_artifact_energy_model_native_mutations_lifecycle directly. The fenestration geometry crate already depends on the derive and native mutation owner, but did not declare the lifecycle crate. Its Cargo.toml now adds the existing workspace lifecycle dependency. The workspace owner is the existing 🧳️native-lifecycle package; no implementation or owner relationship changed.

Independent Python tomllib check 20261230T002058049Z-76496-8hh2wx confirms the manifest dependency and workspace path. Both model and Hub lockfiles lacked the direct geometry→lifecycle edge at that observation and require the coordinator's repo-managed refresh. No Cargo or compiler was started here. The real held release failed on older source; a fresh locked check and native compile are still required.
