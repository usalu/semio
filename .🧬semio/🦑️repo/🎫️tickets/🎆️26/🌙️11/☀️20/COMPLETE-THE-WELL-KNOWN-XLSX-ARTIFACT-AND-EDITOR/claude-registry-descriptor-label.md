# Registry descriptor `manifest.label` failure (interim)

Root cause: nine compiled component descriptors still carry a plain-string `manifest.label`; schema `RegistryLocalizedLabel` requires an en/de object and the Rust sources already emit `LocalizedLabel::native(en, de)`. Descriptors are stale (last regenerated before the schema change).

Stale: cad `spatial-shape`, `aec-building-structure`, `aec-building-energy`; playbook `procedural`; imperative `logic`, `effect`, `control`, `math`, `text`.

Done: decoder `decodeRegistryDescriptorV1(bytes, source?)` names the descriptor path; `readDescriptorJson` passes it; test added in `descriptor-verification/tests` (not yet run). Regenerated `aec-energy` pair copied in (label correct) but its `descriptor_is_fresh` verify still reported stale; to investigate.

Regeneration: `claude-regen-labels.sh [key...]` (keys: spatial-shape aec-structure aec-energy procedural logic effect control math text). First attempts of spatial-shape, aec-structure and logic hit other agents' transient compile errors and must be rerun. Run left going in terminal tab c2 (procedural compile >2.5 h).
