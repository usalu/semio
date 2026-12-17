# Runtime archive caller reconciliation

The native Process build failed because the script-runtime caller still passed `RuntimeStores` to the archive and provisioning-lease APIs after those APIs were changed to require an `Installation`. The caller now constructs one installation pinned to the same user directory, executable name and archive digest, and passes it consistently to fleet acquisition, provisioning lease and verified downloaded-archive installation. It also supplies the distribution archive name and exact byte count to `ArchiveRuntime` for ZIP member selection and verification.

This matches the existing fleet-archive test's installation and descriptor construction. The existing pinned archive length and SHA-256 checks, executable version probe, `SEMIO_TOOL_REPO` binding and installed executable identity were not changed. The edit addresses the four diagnostics in the native build log at lines 7677–7728. The same build also reports separate journal record visibility and tool-declarations import errors outside this change.

Validation was a direct source/API comparison with the existing archive test and all three adoption call signatures. No heavy build was started; a fresh native compilation is still needed to verify the combined worktree.
