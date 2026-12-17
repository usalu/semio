# Green release authority audit

The retained fd89 release source passes its held workspace to the fleet context and the source cut separately supplies the source digest and toolchain identity. Its publication gate requires the workspace to equal the issued original and repository roots. The retained build log identifies the actual output capture under `/Users/ueli/Documents/semio`, so it does not prove that the signer received the frozen source path. The earlier failed signer probe and the successful later probe used potentially different process environments and cache placement; the precise original cause remains unverified.

A local artifact already matching its manifest and owner makes `fleetSetupOutputV1` return `present` before it offers a fleet pack. Green publication requires the corresponding fleet setup manifest, and an ordinary retry alone cannot be assumed to re-offer a previously unshared pack. No signer, receipt, provenance or payload check was bypassed; recovery of that pack needs a verified, admitted re-offer path. An install with fleet explicitly disabled is independently supported as an unfleeted install.

Removed the redundant `PublishingInstallScript` wrapper from the MCP script router. The canonical `InstallScript` already requires publication of the activated generation using its issued original root before the post-install actions; the wrapper attempted a second publication using `repoRoot` and ignored its result.

Focused installer suite with the registered Bun runtime: 12 passed, 0 failed, including the independent SQLite installation-path oracle and original-authority test. No native build, fleet publication, or service restart was performed.
