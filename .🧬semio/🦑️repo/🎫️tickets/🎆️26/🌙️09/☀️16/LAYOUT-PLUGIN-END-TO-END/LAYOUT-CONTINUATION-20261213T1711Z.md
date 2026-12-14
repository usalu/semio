# Layout continuation, 18:11 CET

The host still reports 12,880,867,328 free bytes and an absent dependency backing image requiring 29,177,675,776 bytes. The local loader is blocked. Rust and tools remain mounted. Local reclaim investigation identified up to 7.89 GiB of reported Rust image host-block recovery, below the dependency admission gap even if realized. Two owner-scoped dry runs for retired caches and unreferenced CAS reached the missing `@iarna/toml` loader. No source, archive, shared store, or recent build cache was removed.

## Disk reclaim retry

The disk controller’s existing bounded backoff applied only to successful-but-futile runs. A subprocess that exited with failure and recovered no useful space went back through the fixed cooldown even with a known unchanged collection fingerprint. On the host the prior warden had launched more than 800 reclaim attempts and sampled reclaim processes used hundreds of MB each. The controller now applies its existing bounded retry delays to byte reclaim failures with a stable known collection fingerprint and no useful relief. Changed collection inputs, worsening space under the existing rule, inode pressure and pending relief retain the prompt cadence. Failures still report as failed, and never suffice to publish the proven-futile `stuck` state. Unknown fingerprints retain prior behavior.

The production controller reproduced a third reclaim at 30 seconds in the old implementation where the stable timeline called for two, in managed Node run `20261213T170741267Z-25699-70hvm5`. The fixed implementation matched both neutral timelines and the separate SQLite timeline oracle across 12 samples, including changed-input restart, in `20261213T170824643Z-26046-lqigzb`. Scoped diff whitespace check passed. A warden did hand over on the host. The live sample still showed failed reclaims and does not establish a stable collectible fingerprint, reduced launch rate, restored backing, or build availability.

## Drawing gesture

An invalid Layout Drawing pointer move or release now uses the exact window, surface and pointer to request cancellation and sends a funded partial repaint. The nearest actual Draw owner test exercises foreign-pointer refusal, exact cancellation and a repeated cancellation. The Layout test verifies grant handling and repaint with a Draw owner handle. Registered Rust syntax parsing and the neutral fixture check passed. The owner tests remain unrun because the Cargo path stops in dependency-backed asset generation. Authenticated Drawing creation and durable socket decisions remain pending. [Drawing change and limits](DRAWING-MOVE-ERROR-OWNER-20261213.md)

Native full link, a physically presented signed window, signed React and the authenticated durable Drawing path are outstanding. The goal and ticket remain active.

The managed SQLite oracle independently matched all five Drawing pointer authority vectors in `20261213T171225820Z-27808-3adyxa`. The final disk controller rerun passed both timelines in `20261213T171225820Z-27809-vuqo94`. These checks did not execute either Drawing Rust owner test.
