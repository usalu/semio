# Prelaunch CLI Binding Recovery

Install run `20261216T020720472Z-85840-9fulps` failed E0433 because the generated CLI dispatcher selected `prelaunch::try_run` without a facade binding. The prelaunch implementation already exists as a workspace crate and performs its actual repository Cargo check and cancellation handling. Added the CLI dependency and alias to that owner; the existing Cargo lock already recorded this CLI dependency. No admission behavior was bypassed.

A light independent Python `tomllib` check confirmed the dependency resolves to the intended crate, its `try_run` signature matches the generated dispatcher, and the catalogue selects it. This is wiring evidence; a Rust compilation and installation verdict remain pending.
