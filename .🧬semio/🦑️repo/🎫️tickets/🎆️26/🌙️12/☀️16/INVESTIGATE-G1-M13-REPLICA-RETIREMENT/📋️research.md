# G1 M13 Replica Investigation

- Host: semio-g1-m13.fritz.box, origin g1-m13.
- `repo replica status` reports a reachable store and a running daemon, but the origin is retired by g1-server due to stale-base-write. It publishes and applies nothing until the stale-base guard at publish level 2 is installed and retirement is lifted.
- The status reports 773 incoming queued files, an unverified manifest, 7.0 GiB free with a 4.3 GiB reserve, and quarantined peer deletion batches. The peer batches were not confirmed.
- `repo fleet why-not-ready g1-m13` reports that the origin is retired and only the operator lifts that.
- Recovery remains pending a current binary with the stale-base guard and a safe catch-up and re-admission procedure. Do not lift retirement on the existing publisher.
