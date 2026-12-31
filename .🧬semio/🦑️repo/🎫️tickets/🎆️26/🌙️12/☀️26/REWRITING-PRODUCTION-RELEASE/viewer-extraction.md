# Rewriting viewer extraction

The viewer component is owned by semio-s-artifact-trinity-rewriting-viewer and preserves the viewer::rewriting module structure. It mounts the existing viewer source and unit tests without copying source. Its schema and layout reexports use existing crates.

Static checks resolved all path dependencies and found no restricted viewer visibility that would block sibling use. The editor uses the public messages, rule_views and rule_text interfaces. Package-specific Cargo check was submitted through repo ingress; final build evidence is coordinated by the release owner.
