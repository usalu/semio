# Installer Conflict Verb Dependencies

The e1f733aee64c installer failed compiling `semio-framework-replica-conflict-verbs`: its conflicts module names `semio_framework_schema_validator` without declaring the dependency; its relocate module imports `verify::check` but calls `verify::check` without importing `verify`. The existing validator is already a workspace dependency and the verify function is public.

The conflict-verbs package now declares `semio-framework-schema-validator.workspace = true`, its Cargo.lock package entry names that dependency, and relocate calls the existing imported `check`. No new library or compatibility layer was introduced. The manifest SHA-256 after the change was `250887f9cdc9fa0f6bfa26a178fc828d43717049930b6712921314c55931fe44`; relocate was `0350a59545ae8ad9e9c242f0853b4aae32f45c8f12a604007ffce492a0ad4eb3`.

The retained focused Python TOML and symbol check failed on the missing dependency before editing (`20261209T110447326Z-32488-r18s1c`) and passed after (`20261209T110504873Z-32971-dnbno3`). Bun TOML independently confirmed manifest and lock entries (`20261209T110511575Z-33188-dkass3`). No compiler was run; a new immutable installer cut and its result remain required.
