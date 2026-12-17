# Checkout Short Base Directory Contract

Restored Rust checkout short-base selection to the current directory-only TypeScript contract and updated the stage overlay, stage command and CLI adapter to remove volume observation and switch plumbing. Preserved the newer stage overlay file and custody implementation. Updated the neutral Rust and TypeScript fixtures and removed the obsolete volume fixture. The older pinned Rust source still contained a volume schema reference, so it was not copied wholesale.

Bun run `20261216T083746454Z-48360-0nv6op` passed five placement cases with 12 assertions and an independent Python oracle. The Rust scanner now checks literal `include_str!` and `include_bytes!`: run `20261216T083803726Z-48784-lj579e` scanned 393 manifests and 2,788 Rust files, finding only a test-only missing coverage fixture and the previously noted test-only DSL path. Macro-generated or cfg-specific paths remain outside this lexical proof. No native build was started.
