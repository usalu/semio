# Replica Cut Refusal

Fleet run 20261220T053812311Z-54372-seigk0 was refused before dispatch because g1-m20 had no live cut. The replica daemon publishes .cache/f/replica-cut.json on cursor moves and a nominal 2-second heartbeat; the fleet reader accepts closed records at most 30 seconds old. It is an applied-cursor record, not an attestation or source freshness receipt.

At 05:55:35 the local record existed with origin g1-m20 and 23 cursors, embedded wall age about 25 seconds; at 05:55:42 it had not advanced and was about 32 seconds old, crossing the acceptance threshold. Official repo replica status --json reported native daemon PID 50065 running, reachable and sync true, no health failures, but 9615 incoming events and apply p95 about 398 seconds. This is evidence of an intermittent stale heartbeat and backlog, not proof the daemon is an older generation or that workers have the required cut.

repo replica --help exposes status and verification, but no read-only force-publish or refresh command. A safe retry can be attempted when the daemon itself publishes a fresh valid cut, and must still satisfy worker cut/identity checks; manually editing the receipt or restarting/handover was not performed. No build was launched.
