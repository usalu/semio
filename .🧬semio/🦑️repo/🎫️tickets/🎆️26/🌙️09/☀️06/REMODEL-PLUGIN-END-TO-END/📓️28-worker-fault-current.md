# Current worker fallback fault

The current worker source already uses a pre-admitted, funded retained payload containing the canonical `terminal-fault.json`; worker authority returns that payload for `worker_fault`. The existing Rust fixture checks retained payload bytes and allocation accounting. It was inspected, not rerun.

The focused typed-result test passed using the exact current JSON bytes, the real parser and an independent Ajv schema validator. The old literal-only input still correctly yields the undecodable-fault fallback. This establishes current source behavior, not the contents of an older served core or the cause of the OBJ 1024 failure. No product source was changed.
