# Authenticated XLSX Hub Build Profile

The public resolver originally selected a prototype Original for the exact `os-hub:io-matrix --local-hub` target. The trusted catalog materializer explicitly requests release components, and the fresh component producer requires the requested profile to match the issued Original. The original matrix therefore could not reach a successful trusted bootstrap under that profile. A focused check using the actual resolver reproduced the mismatch before the edit.

The matrix target now declares a fixed release build mode, as the existing trusted-catalog target does. The local matrix rejects a non-release Original before host bootstrap and starts the fresh React shell in release mode. The shared matrix serve wrapper can also carry the admitted profile when it needs to start a shell for a supplied URL. Other callers of that wrapper retain the existing default when they omit the option.

The language-neutral profile case passed the real manifest and shell resolver. Ajv validated the target declaration against the repository build-mode schema. The original default now resolves to release, a conflicting prototype request is refused, and the generated shell command retains both the release profile and loopback Hub URL. All five existing I/O matrix route and XLSX package tests passed. The focused Matrix TypeScript entry parsed and repository diff whitespace checks passed.

The prior prototype process received SIGINT once its exact command and tag were verified. It exited 130 in graph planning and produced no authenticated XLSX result. The corrected owner-only release run still requires live acceptance. The independent Office WebAssembly compile is still active.

The corrected release matrix was submitted with the canonical owner-only option and the XLSX filter. Its source observation closed and its process is waiting for host admission. No second prototype run was started.
