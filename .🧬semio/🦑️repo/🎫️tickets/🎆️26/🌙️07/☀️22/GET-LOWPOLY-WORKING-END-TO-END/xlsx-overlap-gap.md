# XLSX overlap package gap

The XLSX workspace listed the rectangle overlap member, and vocabulary re-exported its crate, but its Cargo manifest was absent and vocabulary did not declare the dependency. The existing overlap and growth implementations are authored. The new manifest mounts the existing root and declares its two actual dependencies; vocabulary now declares the existing re-export's package. Scratch growth depends on value rather than vocabulary, so this carve introduces no dependency cycle.

The ticket verifier `xlsx-overlap-check.mjs` failed for the missing manifest before the change and passed afterward. Offline locked Cargo metadata with `--no-deps` succeeds for the XLSX workspace. This verifies manifest loading, not compilation or full dependency resolution. No heavy build was run.
