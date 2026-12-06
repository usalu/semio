# Windows native report publication

The native graph file writer currently enters the Diagnostics Store only on Unix. Its directory census reads POSIX device, inode, and allocated block counts from path metadata. Windows already has a descriptor-based Workspace entry identity and exact-handle deletion. Its existing source-journal replacement uses a distinct saved-predecessor protocol. Ordinary graph report publication also requires an atomic same-directory commit to a missing name, staged-file ownership from creation through cancellation, and a checked single-link predecessor when replacing.

Workspace now exposes its report-oriented owned-file operation on NTFS. The Windows adapter creates a fresh staged file with read, write, and delete access and exclusive sharing. It retains that handle through the payload flush, physical-stamp and admission rechecks, and rename. Cancellation or refusal deletes only that exact staged file through the same handle. A missing predecessor uses the kernel's no-replacement flag. Replacement uses the caller's held writer authority and its final predecessor check. Windows directory creation confirms an anchored physical directory. FlushFileBuffers applies to the writable staged file. This code does not claim that Windows provides a POSIX-style directory fsync. [Win32 rename declaration](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info) · [Win32 file flushing](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers)

The Windows Store still uses its existing report fallback. Before enabling native report dispatch, its retained-size census needs an anchored allocation-size observation, direct comparison with the retained index from the same descriptor, and a real NTFS run that checks successful replacement, cancellation, competing writers, open readers, and retry. The likely platform observation is FILE_STANDARD_INFO AllocationSize read and checked alongside the current descriptor stamp. The higher-level Diagnostics lease, closed report policy, and named output verification remain the owners of the command effect.

The neutral fixture includes create, replace, a competing first publication, a changed predecessor, and cancellation before commit. The maintained Workspace test and the ticket platform driver share those rows. The driver also compares an independent Python file replacement and checks the actual pinned Windows SDK layout for the handle information calls. [Exact Rust and neutral corpus paths](windows-owned-publication-materials.txt) · [Platform driver](verify-owned-publication-platforms.py)

## Qualification

The independent Python replacement model matched all five outcomes. The actual macOS production Workspace ran the same corpus successfully. The AMD64 Windows probe linked against the live production source and the pinned LLVM-MinGW system libraries. Its import table contains SetFileInformationByHandle. The pinned Windows SDK agreed on the class numbers and native byte offsets for rename and disposition data. Peak compiler RSS was 263,700,480 bytes.

| Subject | SHA-256 | Execution |
| --- | --- | --- |
| macOS ARM64 probe | d23f3321f815550df4193470357bd364a66e72946aafe98d4a58bcfa4c86899d | 5 of 5 passed |
| Windows AMD64 PE | 4a1bc9b4e97ea676e9041f4edd3476dfff8fdb14c38ff3dca4d1e325b2ac16a4 | SDK and PE checked |

The Workspace compiler-input envelope passed for the existing macOS ARM64, Linux ARM64, and Windows x64 unit configurations. The Windows-only adapter was selected only by the Windows configuration. The Windows production unit used 11 files, 153,172 bytes and 1,180 active lines under its existing limits.

Windows execution requires a native runner with an existing short private directory on NTFS. The probe takes that directory as its only argument. Runtime validation on Windows remains open. Machine evidence is under `routes/owned-publication-platforms-qualified.log` and `owned-publication/x86_64-pc-windows-gnullvm/imports.txt` in the ticket generated folder.

