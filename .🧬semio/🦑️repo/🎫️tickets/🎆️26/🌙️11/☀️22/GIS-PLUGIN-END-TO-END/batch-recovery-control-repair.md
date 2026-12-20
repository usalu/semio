# Batch Recovery Control Repair

App-owned native MCP Cargo output `qf3ff80/semio-cargo-logs/cargo-artifacts-Io4R2W.log` failed with E0425 at batch publication `recover_preparation_native`: the retirement control moved to `semio_framework_value_native_decoding_loan`. The exact type is already a dependency and is used by the preparation recovery trait and adjacent fault recovery. The method signature now uses that existing owner, preserving the original control and work/failure result.

The existing publication-close law now reads the language-neutral `recovery-absent.json` and verifies that an absent preparation cannot claim pending recovery or quote a demand. SQLite independently reproduced the absent-case result (`20261220T073955800Z-64530-efiv1q`); Tree-sitter parsed the changed source (`20261220T073955805Z-64531-pe9say`). This does not substitute for Cargo type checking or a funded recovery execution. The focused Rust target is package `semio-os-store-one-item-batch`, test `stage_work_tests::original_publication_verb_close_requires_selected_work`. No compiler or app-owned process was started or stopped.

Final source SHA-256 `9cd349e11125644e7e1d05771719af6ee859975d8b59593024ab954d4fea6b9b`; fixture SHA-256 `4e8434e1e0ed260a2ef2d7ac1b8e9eb7148286edb0f2a5aad516bc49f4abef11`.
