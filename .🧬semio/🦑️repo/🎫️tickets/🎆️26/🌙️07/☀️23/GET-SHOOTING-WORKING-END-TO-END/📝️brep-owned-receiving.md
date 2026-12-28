# BRep owned-receiving feature restoration

The selected Hub snapshot's offline lock settlement failed because Block's BRep feature requested `semio-s-artifact-stdio-semio-brep-schema/owned-receiving`, while the local schema manifest lacked that feature. The package itself exists locally. Its existing snapshot child already implements `owned-receiving` and forwards it to the base geometry capability.

Restored only the already-authored parent feature forwarding to `semio-s-artifact-stdio-semio-brep-snapshot/owned-receiving` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️packages/🦀️rust/Cargo.toml`. No lockfile or unrelated manifest changed. The write checked that no feature section or feature had appeared concurrently.

Authenticated peer g1-m10 supplied the exact repaired bytes, SHA-256 `34222473933e11cf9d28002f1630ed4a35a5cbde0fadf68e505c71c72faac0ba` (`20261228T041405387Z-64904-hgkguz`); g1-m11 supplied the previous manifest, SHA-256 `ff0a9791d2e3f8ae60675ac22fe75d39b9e43f7c268bddfa7cc0909114504d51` (`20261228T041429525Z-67377-eevq3w`). The local repaired file matches g1-m10; removing just the feature block matches g1-m11 (`20261228T041529723Z-73614-7usm5a`).

Independent Python `tomllib` checks were red before restoration (`20261228T041351912Z-63657-n68jmi`) and green afterward (`20261228T041517998Z-72511-1dnolc`). The repository TOML adapter and Ajv independently agreed on the exact two-link feature chain (`20261228T041552722Z-75364-zlazs9`). Actual Cargo lock settlement and subsequent compilation remain the coordinator's validation; no competing Cargo process was started.
