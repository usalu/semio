# Fleet Live Cut Audit

The native replica daemon owns publication: `🔁️replica/🏃️daemon/🦀️.rs:546` calls `report::LiveCut::tick` each loop with the applied cursor map. `🏃️daemon/🩺️report/🦀️.rs` writes `.cache/f/replica-cut.json` on cursor changes or a two-second heartbeat. Publication silently fails if the map exceeds 512 origins, the JSON exceeds 65536 bytes, or directory creation, temporary-file write, or rename fails. The reader rejects cuts older than 30 seconds. The TypeScript publisher additionally refuses a mismatched fleet-status schema.

The observed incoming backlog and unverified manifest do not appear in the native writer conditions. The observed status alone cannot identify which condition prevents publication: verify the running daemon contains this writer and targets the expected worktree, then inspect cursor count and filesystem write access. No supported manual publication command was established; do not fabricate the record.
