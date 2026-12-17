# FEM Window Reset Source Recovery

The shared reset contract and both dimension-specific command modules had disappeared while their facades and tests still referenced them. Restored the shared exact-window resolver and localized faults, the 2D and 3D owner-specific default mutations, and their targeted window/panel dirty scopes using the original recorded implementation in this session. Restored its portable schema, five target fixtures and Rust target test.

Rustfmt parsed all three restored modules. The existing independent Bun/Ajv/Lodash oracle passed five exact target cases and four isolated reset cases. The native runtime fixtures and integrated builds were not rerun in this recovery wave.
