# Warden Reclaim Retry Audit

Read-only observation during the managed React build. No collector, service, or policy was changed.

The observed capacity sample at 1797192754660 ms reported 22,917,038,080 bytes physically free, a hard mark of 14,495,514,624 bytes, and 12,255,359,795 bytes of lookahead. The hard state is based on free space after lookahead; it does not mean physical free had crossed the hard mark. The cumulative counters were 101 started, 78 futile and 23 failed. The last host pass exited zero, freed zero bytes and was in a 300,000 ms cooldown. These cumulative counters do not establish the length or cause of the current streak.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` already backs off repeated futile host passes exponentially to the soft interval. The backoff falls to its base when raw free space decreases, inode conditions deteriorate, relief is pending, or the relevant custody/collectability conditions change. A hard escalation after a soft pass remains immediate. Current telemetry confirms a full cooldown, not a bypass; it does not identify which invalidations produced previous attempts.

`🔌️real/🟦️.ts::measureDiskCollectableV1` intentionally returns unknown for an unrestricted hard coordinator pass. Its supported bounded-area fingerprint records directory mtime and entry count, and cannot detect growth inside existing entries; the falling-free check covers that case. Consequently, treating an unchanged or unknown fingerprint as proof that no new bytes are collectable would be unsound.

A possible future optimization is a separately specified, bounded retry threshold for small host-free changes after repeated futile passes, with tests for eventual retry and immediate genuinely critical physical/inode pressure, escalation, pending relief and ownership changes. It must not infer safety from the directory fingerprint alone. Compare actual time-series invalidations first; the available sample does not prove that this optimization would address the observed cumulative count. Existing host-backoff and below-hard-stuck laws are the relevant starting tests.
