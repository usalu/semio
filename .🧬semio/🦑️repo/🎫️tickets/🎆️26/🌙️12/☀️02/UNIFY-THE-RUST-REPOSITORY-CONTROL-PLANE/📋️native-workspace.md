# Native Workspace Preparation

The Rust launcher prepares local workspace package links after it acquires a verified runtime. It reads the authored workspace link policy and validates the whole finite roster before publishing anything. Workspace manifests must be physical files within the path and read budgets. Paths and package names follow the shared portable schema. Duplicate names and paths, escaped owners, occupied destinations and dangling links are refused before the first publication.

POSIX directory creation and link publication use open directory descriptors and no-replace operations. Windows stages an NTFS junction while holding directory handles, checks the staged directory and target identities, then publishes with no-replace MoveFileW. Publication checks cancellation and accepts a racing link only when it resolves to the same declared owner. The publisher leaves attached and legitimately detached managed namespaces with their existing owner. It rechecks custody before publication, including when another process attaches the namespace during preparation. [Win32 reparse operations](https://learn.microsoft.com/windows/win32/fileio/reparse-point-operations) · [MoveFileW](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefilew)

## Verification

The full native repo binary completed a cold process test on macOS ARM64. The fixture began with an empty runtime cache and no node_modules directory. The binary acquired the actual pinned Bun 1.4.2 fleet archive, validated and published its runtime receipt, linked the declared scoped provider, and executed a script that imported the provider in Bun. The script received an argument with spaces and an empty argument exactly as supplied. A second call reused the runtime and the existing link. Both Go fallback paths were disabled for both calls. [Process harness](📜️verify-workspace-cold.py)

Fifteen focused Rust tests and four independent Ajv tests passed. Rust checks compiled the CLI and its tests for Windows GNU and Linux GNU. Live Windows junction verification still requires a Windows host. Explicit runtime mirrors and initial HTTPS downloads remain a separate provisioner path.
