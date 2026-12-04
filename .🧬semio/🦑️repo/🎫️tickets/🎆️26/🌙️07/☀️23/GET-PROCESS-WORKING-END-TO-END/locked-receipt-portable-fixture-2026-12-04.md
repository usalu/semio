# Locked Receipt Portable Fixture

The portable fixture runs the receipt entry point in a Python child process and substitutes synthetic Cargo and Rust version and graph responses at the process boundary. It checks the existing receipt reuse, mutation, regeneration, and malformed-graph refusal cases; the build log is simulated by the fixture after receipt acceptance. The original Cargo shell integration cases remain enabled when zsh is available outside Windows.

On macOS, all four portable and zsh integration cases passed. Native Windows execution remains unverified. No live build scripts or source snapshot were changed.
