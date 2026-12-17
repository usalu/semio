# Guarded shell-owned producer admission

The staged child `wgpu-canvas-shell-admission-dec13.zip`, SHA-256 `f602aa300a9b502ef734c415221a6435412b580ae82fcec5bf8b352d70c2cb23`, is based on the fully composed `wgpu-mounted-canvas-admission-candidate-dec13.zip`, SHA-256 `bff324e0056695647d7a4c616c527d788dfe3976f7c60bc9b23c1f03a17675e7`.

The original-job caller is the shell main-window phase 4. Its persistent child cursor owns the requested limits and pending producer; an explicit paid request is accepted only for an unpainted current window. The actual phase-4 branch advances the concrete cursor admission, checks the current window against the retained window identity, and holds any admission failure in the document owner. Shell phase changes, per-window document reset, and `FrameBuildCursor` cancellation now check and retire the admission owners before dropping the child. No request is made by default, and the managed scene paint gate remains closed.

Run `20261213T075624215Z-78124-md1n5i` parsed all three staged production modules and linked the real mounted producer with the exact cursor admission, shell ownership helper, and extracted phase-4 branch. Two native tests passed: funded request and cancellation of a pending box; and funded installation followed by stale-window refusal. SQLite 3.50.4 matched the owner-emptiness cases. The native harness uses a small shell cursor double; it is not a full shell typecheck or proof of a complete rendered frame.

An actual coordinator must explicitly supply limits while holding the current original Job and bound window. The current patch intentionally supplies no automatic policy, and a managed paint still requires the separate same-source producer loan, credit partition, and interrupted-receipt recovery before it can run.
