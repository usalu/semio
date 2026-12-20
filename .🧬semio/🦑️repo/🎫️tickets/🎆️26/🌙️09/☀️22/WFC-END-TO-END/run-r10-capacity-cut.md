# Capacity And Replica Cut

At 19:06 the capacity queue head was a cargo request waiting over 52 minutes for memory; following cargo requests waited for queue order. Six grants were active. The warden reported normal pressure, no hold and no suspended processes. The documented queue ages requests and reclaims dead grants; status showed no safe stuck-suspension recovery. Preserve active work and wait for capacity release.

The daemon published a fresh local replica-cut record. A read-only invocation of the live TypeScript readReplicaCutV1 accepted it at 19:06:53 with 23 origins; server cursor segment 1489 byte 1038104, local cursor segment 7 byte 824599. This proves the live TypeScript cut gate accepts that record, not that the launcher-bound native reader or a worker accepted it, or that local edits were published. Official replica status still showed 119739 incoming, outgoing null, and unverified shared source. No remote build was launched.
