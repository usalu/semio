# Core Fixture Recovery

Read-only inventory of all reachable enrolled replicas found one exact restorable Rust test: `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🧪️tests/recovery-child.rs`, restored from g1-m08 after its owner matched byte-for-byte; 8274 bytes, SHA-256 `b3aa8a0beb8508c8c346ac2c1b29322aa3e95efb5b5e52011faca4286019f7f3`. Its nested `recovery.json` already exists and matches the peer. The recovery script verifies response length and digest and writes only absent files exclusively.

The pack string-token JSON is under `#[cfg(test)]`; no reachable replica had it. Neither the original-decoder `own-recovery.json` nor the DSL receiving bank file was present on reachable replicas. g1-m08 held the three construction-effect fixture JSON files, and g1-m04/m12/server held fresh-request, but the live owner differed on checked peers, so they were not copied. Job observed fixtures are assigned to build recovery. No compile was run.
