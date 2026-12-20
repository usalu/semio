# Sidecar Investigation

The fleet-host and fleet-power logs contained repeated Bun startup errors for a missing `windowsFileTimeUnixMillisecondsV1` export. The current source file `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts` now exports that function, so those log entries alone do not prove a current missing export. Inspect current heartbeat and restart behavior before editing shared source. The power log also contained intermittent power observation failures. The replica's incoming queue had fallen to 40,154 and read-only verification remained running.
