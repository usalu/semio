# Owned DSL receiving lock alignment

Removed the obsolete direct loan edge from 4 existing production lockfiles. 0 matching production lockfiles already lacked the edge. Each changed file retained the loan crate and every other dependency and package record. Independent TOML parsing verified the exact one-field change on each file. Historical ticket probe assets were excluded.

- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/Cargo.lock
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.lock
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/Cargo.lock
- ✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/Cargo.lock
