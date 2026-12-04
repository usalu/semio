# Process native recovery and nested build diagnostics

The prior macOS History capability command sealed source root `c2982867c931` and entered `build:implementation-source`. It ended with `Original nested build caller authority required` (reference `71ee6961`) before a Rust test verdict. The checkout has released that held root. The previous diagnostic combined schema rejection, a relative workspace root, and a checkout identity mismatch, so the prior log cannot identify which predicate failed.

The nested graph reader now reports those three failures separately and retains the original admission conditions. Its language-independent corpus includes both roots of a valid snapshot caller, a foreign checkout, and a relative root. The Ajv-backed corpus reproduced the missing diagnostic before the change. Seven focused Bun tests passed with 183 assertions after the change, including the independent frozen-origin checks.

The previous centered Mesh test stopped during strict snapshot capture before its command started. The recovery controller now preserves a log per attempt and recaptures at most twice after that exact pre-execution refusal. It returns immediately on a real test result or any other error. A local controller check used the two prior logs and covered successful recapture, exhausting attempts, and a terminal test error. The new native owner 94447 started with History and will run centered Mesh next. Its first command is currently waiting on the repository edit-health gate. The original owner 96104 still owns Metal separately.

The existing Process3D development launcher 48634 remains active in the descriptor build. A process-tree TCP check found no listening socket.
