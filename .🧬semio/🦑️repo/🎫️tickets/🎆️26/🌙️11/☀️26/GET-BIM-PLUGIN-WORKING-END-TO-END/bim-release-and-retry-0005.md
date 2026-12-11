# BIM Release And Acceptance Retry

The readiness install published and activated generation `924a1c65d8b98debb289c7b5f9336dc25a108c74bb184e4f6ae2b4332766c3ac` from immutable source `7507463f05fb4ed4984bc5dd553348a75d7109ceb189a553b17c06a543d41c6c`. The installed executable SHA-256 `358e9c5593706ae0ed0b2ce47ea725108ef063a7db9f39aad0b1b2e9aff4c347` agrees with both published receipts. The expected raw schema and build policy were found inside the executable.

The live capacity schema lost the required `Protocol.const.argvEnvironment` field in a concurrent update. A one-field recovery restored the declared `SEMIO_REPO_ARGV` value and retained the live prose change. The earlier raw-byte release watcher had rejected the combination and timed out without starting a test. The next preflight compared the repository's actual ledger contract by selecting the declared JSON pointers and removing only schema annotations, keeping named fields and data verbatim. It proved that live and embedded ledger contracts match and that the build policy is byte-identical. The ordinary two-suite test-file operation started as `20261210T000520060Z-90614-kb7bnk`. It began with edit-health quiet windows. No six-case verdict was recorded yet. [Capacity field recovery](capacity-argv-policy-field.patch)

The retained browser retry `20261209T234234108Z-60299-bvwysi` was admitted for one job and 2,048 MB, finished overlay copy, and entered overlay proof. Both cache-miss fix files still match their verified hashes. Its independent publication watcher is live. Native WGPU House and the actual browser phases remain open.

[Installer policy recovery](reinstall-argv-policy-recovery-0001.md) · [Earlier Stdio handoff](stdio-release-handoff-2349.md)
