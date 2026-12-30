# Reinstall Policy Reconciliation

The held base and local version differ exactly by the checked module alias and visibility refactor. The held peer version replaces the old quiet timing keys with the shared source-flux policy and includes other peer changes. The proposed merge retains the complete peer version while preserving that local module alias and visibility; it has not been applied by this generator. All three inputs were SHA-verified from recovery, and the current source matched the held local bytes. A fresh peer comparison and Rust validation remain necessary.

Local: `5ac206d663b2cf3f120c03137824dcbfdfa3a46e2bd5ea970669ab2749105029`. Peer: `4eddccc50cb7cf5c44d1b0d1fab75362a41016795ad59143e21372eaec5835fb`. Base: `17e862c319ef17b49dd0b74754e3924720b0da4735680fb3c79ffa307792f381`. Candidate: `79cbabdf63d6899b17b75a921e46d9075504a95b0d033adbf723886fe923fee5`.


At 00:28 the current g1-server bytes were fetched and SHA-verified as the held peer digest. At 00:29 the candidate was applied only to the held source after rechecking the local digest, hold, and all three backups. The Python policy reference check and independent Ajv validation both passed after failing on the original. The updated SHA-256 is `79cbabdf63d6899b17b75a921e46d9075504a95b0d033adbf723886fe923fee5`. The old, peer and new bytes were retained and the recovery mirror verified 1,537 payloads. The Rust formatter check timed out waiting for resources; no Rust parser or native build verdict was obtained. The conflict was not resolved.


The first Ajv test draft had an over-escaped extraction regex and incorrectly passed without extracting keys. The regex was corrected; the corrected Ajv test failed on the original tree and passed after the merge, independently confirming the Python check.
