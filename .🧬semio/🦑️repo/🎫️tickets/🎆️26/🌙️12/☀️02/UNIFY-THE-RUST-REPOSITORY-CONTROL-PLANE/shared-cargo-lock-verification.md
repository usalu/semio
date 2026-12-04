# Shared Cargo lock verification

A replica edit had already reconciled the duplicated `semio-framework-repo-test-file-plan` entry by the time the live lock was read. The sole remaining entry lists all nine dependencies of the current production manifest, including the build catalogue and test-file contract. An independent TOML audit keyed all 1,801 lock entries by package name, version and source and found zero duplicate identities. [Manifest and lock audit](🗑️generated/shared-lock-audit.json)

Pinned July 20 Cargo resolved the actual shared workspace with `metadata --locked --offline --format-version 1`. The managed offline cache supplied the full graph, with 684 workspace members and 1,801 resolved nodes. The resolved test-file planner dependencies matched the manifest exactly. Cargo exited zero with empty stderr. The earlier smaller ticket cache lacked `khronos_api` and could not run the full graph; the successful check used the existing managed cache. [Resolved edges](🗑️generated/shared-lock-resolved-edges.json) · [Cargo diagnostic stream](🗑️generated/shared-lock-managed-all.stderr)

The shared lock’s SHA-256 was `29f52cb79d49a7e97bed87c76a0bd3feb58d2881fde27b99bd669a84836b8e4d` before and after the read-only resolution. Verification used the existing replica bytes.
