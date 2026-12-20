# Sidecar Heartbeats

At 1797788930658 ms, fleet-host and fleet-power reported heartbeats approximately 17 seconds old. Their most recent log modifications predated those heartbeats by about 59 and 41 minutes, respectively. The missing-export messages therefore describe an earlier source state, not a contemporaneous failure. Both sidecars had recently restarted, so their restart cause and long-term stability remain unverified. No source was changed based on the stale errors.
