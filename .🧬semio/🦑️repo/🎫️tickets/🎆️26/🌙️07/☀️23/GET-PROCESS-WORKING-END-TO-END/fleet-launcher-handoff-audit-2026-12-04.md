# Fleet launcher registry handoff

Recorded 2026-12-04 05:36 CET.

The macOS g1-m03 workspace stage is still in backoff on attempt 15. Its retained executable reports the private registry handoff argument as a command that needs the full repo executable. The current Rust entrypoint looks for a sibling `repo-build` before using the installed bootstrap launcher. It forwards the verified registry envelope as the first argument. The current Go entrypoint calls `BindInvocation` before command routing. That receiver consumes the envelope and verifies the checkout identity and exact registry bytes.

The current Go receiver passed all five cases of `TestRegistryVerifiedHandoff` under the repository toolchain using the canonical source overlay, with an uncached test result. The direct script invocation exited before running Go because it lacked an Original Script invocation. The toolchain diagnostic verifies the current receiver and fixtures. Worker g1-m03 has supplied neither a new executable identity nor a successful retry. The rejection is consistent with selecting a retained executable without the current receiver or selecting another frontend as the retained executable. The failure text alone does not distinguish those cases.

The fleet recovery condition is a workspace-stage run from a source snapshot that includes the Mesh owner row and, on g1-m03, a verified frontend and retained launcher pair from one installation generation. Keep the checked registry argument on the handoff so the receiver can enforce the same checkout and bytes the Rust frontend verified.
