# Snapshot Clone Compiler Source Limits

The changed `semio-framework-repo-source-inventory` crate fits its existing limit on each pinned release target. Cargo emitted the locked, offline build-unit graph without spawning a compiler. The source checker evaluated cfg from the pinned Rust compiler and read every selected physical source beneath the canonical root. No selected generated input was missing, and workspace lock SHA-256 `4ac5f4acc54c7038582e425c49841c4b132f03e663b70d4fc684b24ddd7c1cca` stayed stable.

| Target | Files | Source bytes | Active lines |
| --- | ---: | ---: | ---: |
| macOS ARM64 | 14 | 56,612 | 993 |
| Linux ARM64 musl | 13 | 52,849 | 758 |
| Windows x64 MSVC | 13 | 52,849 | 764 |
| Limit | 32 | 262,144 | 4,000 |

The Linux and Windows numbers establish compiler source attribution and budget fit. Native APFS clone behavior is tested separately on macOS.

The two current held-Cargo material rosters resolve to 13 unique live paths. All three older executable-mode paths are present in the newer roster. The two root-config fixture files retained their exact bytes. The subsequent bounded actor changes superseded only the shared Cargo Source verifier. Every current file matched its newest witness. The normal five-root combined TypeScript qualification was also clean, with exact inputs stable.

[Reproducible compiler audit](audit-snapshot-clone-source.py) · [APFS directory clone](apfs-snapshot-lane-clone.md) · [Held Cargo Source qualification](native-held-cargo-source-observation.md)
