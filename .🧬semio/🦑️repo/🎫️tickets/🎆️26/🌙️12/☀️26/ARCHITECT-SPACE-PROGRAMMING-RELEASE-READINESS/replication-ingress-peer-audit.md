# Replication ingress missing owners

Live `📡️replication/📡️wire/🎮️command/📥️ingress/📄️command-page-behavior/🦀️.rs:5–6` explicitly names `🎟️paid/🦀️.rs`; the owner was absent, not a default Rust path issue. In peer read receipt `20261227T080610376Z-30182-zldypq`, m21 lacked all five requested owners. Receipts `20261227T080610378Z-30184-ohe8nn` (m17) and `20261227T080610376Z-30183-zukv6x` (m08) both lacked incremental and bound; they agreed on single-batch SHA-256 `31609cee3f408e68576fee0e081ed67328f9c6bb6a90a4c6fe2c9030dd7c9630`, but their paid-root and owned-page versions differed. These incomplete copies are not a coherent five-file batch.

The coordinating owner independently located a complete newer five-file batch on m20, with agreement from m16 on the three shared owners and m03 on incremental, and owns its restoration. No files were restored in this audit.
