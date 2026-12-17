# Dashboard Large Head Frame Admission

The daemon stops reading a client when its ordinary unread buffer reaches 8 MiB. The wire supports frame bodies up to 16 MiB. Previously an admitted larger head frame stopped at 8 MiB with no complete frame available to decode, so the daemon could not progress. The fixed-size read slice could also overshoot the nominal 256 KiB turn allowance on short peer reads.

The read loop now caps each transport read by the remaining turn and unread allowances. The unread allowance grows only to complete the checked head frame. It reuses the framer's existing length validation and returns to the ordinary allowance after consuming that frame. Normal queue order and the frame-count bound are preserved.

The ticket's `dashboard-large-head-frame-probe.py` compiles the live encoder, frame buffer, and daemon receive loop with a scripted transport and a framing-only payload observer. The closed `large-head-frame-receive.json` traces in the dashboard IPC fixtures cover two small frames, a 9 MiB head followed by a small frame, a 16 MiB total wire frame, a paused large head, nondividing short reads, and back-to-back large frames. SQLite independently calculates expected byte and frame boundaries.

- Before the change the exact Rust run `20261217T073543007Z-11351-wrfjxb` stopped the legal larger frames at 8,192 KiB without decoding one. The short-read turn reached 266 KiB.
- After the change all six cases passed in a 384 MiB grant on pinned macOS Rust and SDK 26.5. The latter turn stays within 256 KiB. Two consecutive 9 MiB frames advance separately with a peak of 9 MiB in unread bytes. Repo run `20261217T073635321Z-12027-rtk3b9`.
- SQLite matched all six traces in `20261217T073531800Z-11148-feb2ey`, and Ajv validated the fixture and schema in `20261217T073646209Z-12167-28xhsb`.

The reported maximum is the framed unread byte count. Allocator capacity and process RSS remain unmeasured. Its command payload observer exercises frame delivery without decoding a task request or launching a task. Live socket and Windows pipe behavior remain unverified.
