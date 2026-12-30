# Restore retirement preflight

The observed retirement demand is 65,801 release bytes. The fault receipt reports 989,191 bytes already released; together these need 1,054,992 bytes, 6,416 beyond a 1 MiB grant. This supports a short remaining grant, but does not by itself establish the outer caller's renewal behavior.

The hydration active owner now quotes its next exact demand before entering its close effect. If the effective current grant does not admit that demand, it returns without charging performed fuel. The existing hydration batch's zero-delta and zero-work return then yields before the idle observer, while an admitted close that spends work and remains stuck still reaches the observer. The existing physical-demand fixture now checks unchanged fuel and the new-turn flag for a short grant, followed by fully funded release and frame retirement.

The test-file dry run resolves to the native hydration-unit Cargo suite; it was not run because this task forbids heavy builds. The coordinator must overlay the preflight and the live active-demand, new-turn and hydration batch changes onto the pinned candidate and run the real browser gate. This change alone does not prove that the outer caller renews the release stock.
