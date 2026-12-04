# Cargo frozen-lock export audit

At inspection, `🏃️process/🧰️tools/🏃️run/🟦️.ts` imports `cargoFrozenLockCommandV1` from `🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` and calls it when deciding whether a Cargo request can be classified as `tool-query`. The named export is absent from that owner file and from the searched repository sources. This makes the import fail before any tool command is selected, explaining the observed failure of even a Bun query.

The importer and Cargo grant schema had the same fresh modification time, while the implementation file was older. This is consistent with an incomplete concurrent change, although timestamps alone do not prove an active writer or intended implementation. The call changes admission classification; returning a guessed value or removing it would alter that behavior. No peer source was edited and no active job was interrupted.

A subsequent reread found the peer had added `cargoFrozenLockCommandV1` to its owner module. The source-level export mismatch is resolved; frontend execution was not rerun by this audit.
