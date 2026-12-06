# Dashboard endpoint custody

## Reproduction

A private checkout moved while its first daemon was paused. A different daemon then opened at the old pathname. The frozen predecessor `df95b37167b91d30066ec1fc5bc14d270930b62b41de76c69ebe3b453f5e4308` returned the replacement daemon's PID when asked for status in the moved directory. The authentic replacement responded at its own root. Both results reproduced in English and German. [Headless reproduction](🗑️generated/routes/dashboard-endpoint-custody-red.log)

## Ownership

The listener publishes a version 1 receipt with the address, canonical workspace key, device and physical directory index. The listener uses the directory identity captured by the workspace lease, checks it before binding, and checks it again before publication. The endpoint reader holds the workspace through the filesystem owner, reads the bounded physical record, and checks its workspace authority. The Unix connection verifies its peer and rechecks the directory identity before adopting it. Windows also checks the workspace's local named pipe and repeats the physical check after the pipe server check. The maintained relay changes the address in the real same-workspace receipt while preserving the original authority fields. [Authored material roster](dashboard-endpoint-custody-materials.txt)

## Checks

Ajv 8.20.0 validated all nine neutral test cases against the authored schema. The exact Rust endpoint and lease modules compiled against the identity-verified a0b74 archive closure. The independent physical test rejected the receipt after relocation, rejected a copied receipt at the same name after physical replacement, rejected the pre-connection identity and both stale startup operations after replacement, and preserved the successor's receipt. Three Rust tests passed, including the neutral case and lease case. The focused run used 186,269,696 peak resident bytes. [Independent schema oracle](verify-dashboard-endpoint-schema.mjs) · [Native endpoint-owner run](🗑️generated/routes/dashboard-endpoint-owner-proof.log)

Pinned Cargo accepted the live lock in locked offline mode. Its bytes matched the private lock used for all 380 first-party unit checks on each of macOS ARM64, Linux ARM64 musl, and Windows AMD64 MSVC. The audited lock digest was `6e808050823ac717e12eef10d5f7f52da427df3ff4928db6b55c160ef81a52a0`. The current dashboard wire package used 184,529 source bytes on all three platforms. [Source envelope](🗑️generated/dashboard-endpoint-envelope)

The full standalone command and live session drain are awaiting a runnable linked binary. The maintained headless test checks both locales and verifies that the relocated checkout can subsequently start a daemon and report its own PID. The shared normal Cargo request is the common compiler owner. The independent bounded lifecycle path has exact release archives and uses the matching Rust LLVM linker and installed macOS 26 SDK. [Headless test](verify-dashboard-workspace-retirement.py) · [Retirement evidence](dashboard-daemon-workspace-retirement.md)

## Integrated physical macOS verification

The actual standalone daemon and client, linked from the dashboard archive in the shared integrated CLI build, passed four physical endpoint controls. Both English and German refused the moved checkout's copied endpoint receipt while the unrelated successor was ready. The moved checkout started its own daemon in both locales, and its own endpoint and the unrelated successor's endpoint both worked.

Executable SHA-256 `6c62e50398706494ebf94149fd0e07812c738102179b75b4456af10065016c7d`. The link archive SHA-256 was `eb11b7f45c7143c5c1fcf8329d70704fc4b00cbf3787a600c647e86fbaddd3d6`. Machine evidence is in the ticket generated directory under `routes/dashboard-standalone-integrated.log` and `routes/dashboard-endpoint-custody-integrated.log`. The endpoint gate exited 0.
