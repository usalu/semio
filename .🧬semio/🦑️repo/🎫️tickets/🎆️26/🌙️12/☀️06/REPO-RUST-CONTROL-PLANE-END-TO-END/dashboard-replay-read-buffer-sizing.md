# Size Dashboard Replay Buffers on Demand

The daemon checks each followed log while looking for its next output frame. It used to reserve the entire 32 KiB chunk buffer before it knew whether the log held any unread bytes. A caught-up cursor returned immediately and discarded the unused capacity.

The poll now starts with an empty buffer. A hot log reserves the known number of available bytes once before appending its ring slices. Archived data uses its existing sized read. A caught-up cursor and an unavailable archive can return without scratch capacity. The output frame limits and delivered byte ordering retain their existing handling.

The ticket's `dashboard-replay-read-buffer-sizing-probe.py` compiles the live daemon frame selection and live hot/archived log read, and records the output vector's capacity at each read boundary. The neutral closed fixture in the dashboard replay tests covers 128 caught-up followers, a live log behind idle followers, a wrapped ring, an unavailable archive, a short on-disk segment, and an output split at the 32 KiB chunk limit. SQLite independently derives the expected reads, sizes and output counts.

- In the pre-fix run, 12,800 idle reads accumulated 419,430,400 bytes of requested scratch capacity and produced zero payload. Repo run `20261217T081429195Z-46065-d0dq8n`.
- After the change those same reads reserve zero scratch capacity. The partly active 128-session scan reserves 32 bytes and delivers the same 32 bytes, down from a cumulative 4,194,304 bytes. All six exact Rust cases passed in a 384 MiB grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T081526027Z-47000-qefjlw`.
- SQLite matched all six traces in `20261217T081439723Z-46257-bg5xdx`, and Ajv validated the fixture and schema in `20261217T081548134Z-47316-yojfq0`.

The counts sum scratch capacity across calls. Simultaneous RSS and live terminal latency remain unmeasured. The archive fixture uses only its ticket-owned temporary segment. The pre-fix capacity invocation used an available stored scheduler after unrelated live tooling failed to load. The probe explicitly read live dashboard Rust in both runs.
