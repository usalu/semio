# G1 M08 Replica Health

On 2026-12-16 this session ran on semio-g1-m08. The supplied local prompts name other machines and identify g1-m08 as a mesh peer to test, not a machine requiring one of those procedures.

The replica reports its daemon running, synchronization on, the store reachable, and its converge record converged. The fleet mesh sidecar runs and the reach report lists several reachable peers, including g1-server. These observations do not prove every peer can reach this machine.

The origin is nevertheless retired: g1-m03 recorded a probation breach involving a put of `✏️s/Cargo.lock` that differed from that path's head. `repo fleet why-not-ready g1-m08` confirms retirement blocks fleet readiness and says the operator lifts it. The replica code describes a receive-only resynchronization following a lift. A lift or rebaseline was not attempted because the cause and safety of the contested content have not been established in the live, concurrently edited tree.

The fleet status reports approximately 18.6 GiB free, below its 24 GiB warning threshold. The host had active work and memory admission was constrained. A dry-run collection was requested for cache images, leaked images and overlays; check request ea8711185ffb for its result. Replica status also records held stale events from other origins, including g1-m11 and g1-m14; these need their own current-code recovery.

The source prompt is `26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING/local-prompts-2026-12-16.md`. No other machine was operated on during this investigation. Further recovery requires examining the retirement record, the contested lockfile's current fleet head and the receive-only drain/lift procedure, then verifying publication and fleet readiness.
