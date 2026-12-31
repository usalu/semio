# 📴️ g1-m03 no longer sends (31 December, 17:40; read only)

**Answer.** The sync of g1-m03 ended itself at 17:33:58 and started again at 17:34:01. Since then it only receives (`publishGround: unsealed`, first seen 17:35:47). No healer, no landing and no person did it.

- **Measured, its own log:** "The loop made no progress for 1200 s in the lap publish; ending for the supervisor to start it again." (limit `stallMilliseconds` 1,200,000 in `🔁️replica/🏃️daemon/🧬️schema/🔣️.json:77`). It had been in `publish` since 17:13:58. The round before took 1,052 s, 1,035 of them `publish`; so it had been close to the limit for hours.
- **After the start:** "This binary is not a sealed one of the store (pinned, sealed or green): the daemon only receives and publishes nothing." The same cause as on the seven others.
- **The healer pause does not protect from this.** It was set at 17:32:51 and held; the program ends itself. That holds for g1-m06, m11, m17 and m20 as well.
- **At risk next:** every sending machine whose round gets near 20 minutes. At 17:38 none did: m07 20 s, m10 13 s, m15 35 s (17:26), m18 50 s (17:26).
- **Open:** why `publish` takes 17 minutes there; how much of its own work was not sent at 17:13; which machines with own unsent work were not secured.

`sync: false` in `attest.json` means only: no finished round for 30 s (`🏃️daemon/🛡️fleet/🦀️.rs:36`). It is no switch.
