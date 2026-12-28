# Shipped fleet native ownership law

The active family builders register document runtimes through `runtime_host_artifact` or `host_artifact`, independently of the native factories they add through `artifact_kind`. The stdio router assembles its runtime through its assembly plan. The catalog exposes owner-specific native kind validation and complete runtime declaration codec rows.

The shipped-fleet law checks every package's native kinds against the owner-specific inventory, rejects kinds for non-owners, and compares each family's hosted document codec rows exactly with runtime declaration rows for its opened kinds. It checks full kind coverage and rejects duplicate hosted rows. It retains the router's no-hosted-rows assertion.

Verification: inspected the router and family builders and the catalog validation APIs. A `repo test-file --dry-run` request for the shipped-fleet source did not return after more than 70 seconds and was cancelled; blocker g1-m11-882 was reported. No test or cargo build was started because other builds are queued.
