# Puzzle Host Check Evidence

PID 62637 was observed running the repository Cargo ingress with `--store=shared --configuration=prototype -- check --keep-going --lib --message-format=json --manifest-path ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml --jobs 1 -p semio-s-artifact-puzzle-2d-retained`. It selected no explicit target, so this was a host check, not the browser Wasm build. A process observation found no direct child at that instant; the process later disappeared. Disappearance alone does not establish an exit status or result.

The local replica edit-health report returned `rust: unchecked`, reason `cargo exit 1`, with no files or diagnostics. It does not identify this PID or command, so it cannot be attributed to the check. No terminal output or official result attributable to PID 62637 was found in the current ticket.

A successful host check would compile the retained crate's `Puzzle2dExportWork: Send` assertion, but cannot prove Wasm compilation: target and `InteractiveJob` conditions differ. Shared Cargo cache can reuse only matching units; host `check` and Wasm build units have different target and output identities, and the repository Wasm producer selects a compiler store lane with `unitCache:false`. No build was started in this audit.
