# Release Lock Audit

`runAcceptReleaseNormsScript` calls `runBuildScript`, then holds the published cohort while verifying pages and running Norm routes. `runBuildScript` invokes `orchestratePlayReleaseV1`, whose drive callback calls `buildReleasePipelineV1` with browser facet and repository Cargo network. Its comment states graph tasks realise all play release components before this driver.

The live `semio-plugin-composition-publication` normal manifest is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/📦️packages/🦀️rust/Cargo.toml`. Its normal dependencies include `semio-framework-artifact-reference` and `semio-framework-trace` as workspace dependencies, among other path dependencies.

The exact release component Cargo workspace and lock set, and whether their publication dependency edges match this manifest, remain unresolved. No conclusion about lock placement can be made from fixture data. No builds were run.
