# Lane IN5: repo-mcp:install flights 50+ (wave 12/11, from 21:26)

## Flights
- Pre-flight check `repo cargo check -p repo-cli -p replica-engine -p replica-daemon`: failed E0061 at replica engine 🦀️.rs:795 (`follow::is_older_copy` called with `&self.settings.store` while the peer's signature had no store). A peer (OLD) then re-aligned both sides (4-arg signature + call, no `published_before`, TS `olderCopyV1` without `publishedBeforeV1`; verified 22:00 as the coordinator asked); check green afterwards (exit 0).
- Flight 50 (21:35-21:48, `🗑️generated/in5/flight50.txt`) FAILED: `semio-framework-capacity-decision` exceeds its source boundary (262478 of 262144 bytes = lib closure 101711 + the included 160767-byte host-capacity schema JSON; `repo cargo check` passes because only the install admission applies the limit). Fixed by shortening 12 verbose docstrings in decision/{🦀️,💳️charge,🎫️queue,🛤️light-lane,⏳️eta}/🦀️.rs (no code change; now 262009 bytes, 135 bytes headroom; check -p capacity-decision + replica-engine green).
- Flight 51 (21:55-22:06, `flight51.txt`) FAILED: `semio-framework-value-retirement` exceeds its source boundary before the compiler: 17 files, 263098 of 262144 bytes (954 over). Cause: a peer's in-progress "cold run" feature (git diff vs HEAD: `chain_work_ceiling`/`retire_cold_run`/`pair_cold_run` in 🦀️.rs, `refuse_repeated_denial` in 🎮️controlled, `COLD_RUN_STEPS` in 🧱️record; RET lane). Not trimmed by me: no safe 1 KB of fat (blank lines ~240 B), and the real fix is a crate split (e.g. 🎮️controlled 62 KB / 📋️collection) by the owner, or a deliberate raise of `rust-source-boundary.maxSourceBytes` in value-retirement Cargo.toml.
- NO generation landed in this lane; no restart done; fleet unchanged since flight 49 (c49831cbece2, boot v21 source).

## Not done
- Boot-v21 refresh / duplicate boot loop verification on g1-server after a landing (nothing new landed).
- Requests still pending (BKR/RCV/OLD/PRF/SWH/NEW/WK2/WKR/PST/CAP/RET/FEM/CLO/VTC) are carried by the next successful flight.
- Flights 52+: blocked on the value-retirement size.
