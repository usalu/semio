# Replay ingress authority investigation

The mounted `📄️docs/🦠️envelope/📥️staging/replay-ingress.rs` is absent, and no authored file with that name was found under the plugin tree or this ticket. Its mount, component field, lifecycle calls, and two native tests remain present.

`StrictArchiveWitness` retains the inspection operation, epoch, document incarnation, Store generation and content revision, and child generation. It does not retain the inspected archive or an archive-indexed membership authority. The witness is issued after the inspected replacement reaches Ready at the unchanged Store frontier. The existing Store parent replay probe verifies an incoming operation against the live Store and explicitly returns unqualified coverage even when its payload matches. Live Store membership or payload equality cannot establish that an independently supplied inspected archive contains a frame.

A sound ingress needs inspection to issue a retained, bounded archive-frame membership authority and bind it to this witness, then to preserve the incoming source and all comparator loans across bounded polls and cancellation. The current single-payload boolean test does not establish that authority or the protocol’s ordinal-indexed coverage. Implementing its positive result from the live Store would produce an unsound classification. No replacement source was written.

Native compilation and lifecycle tests were not run in this pass. The missing mounted source independently blocks compilation. The existing integration test `inspected_archive_ordinary_replay_is_qualified_only_after_acknowledgement` requires the missing authority and cannot currently establish the requested result.

## Native composition boundary

The active Store supplies `replay_large_source::ReplayLargeFrameSource` (funded page reservation, append, sealed unique original identity and paid payload transfer), `replay_ordinary::ReplayOrdinaryAdmission` (canonical single ordinary frame, original identity and document binding, separately owned decoded row), `RetainedCommittedEditSearch`, and the selected `ParentReplayProbeFactory`. The app factory hook landed during this pass. Store tests already exercise denied factory grant and fuel, exact incoming address substitution, source identity substitution, incremental comparison, cancellation and terminal box release.

A complete composition must keep the source boxed because its view identity uses the address of the source’s payload; it must keep the decoder and its row alive while the search and probe retain the row address. A retained owner needs the concrete app snapshot and mutation types to hold `OwnedParentReplayProbe`, and thus the `EnvelopeJobs` field must become generic in the app type. The search must complete against the same row before the selected factory takes it. Every continuation must preserve the exact source, document, inspection witness and Store generation.

On completion, the probe can report `ArchiveAuthorityUnavailable`, `PayloadMismatch` or `Cancelled`; none establishes an archive coverage boolean. Probe closure and its paid factory release precede decoder retirement; decoder retirement precedes source payload retirement; source allocation release and acknowledgement follow only after those cursors are terminal-empty. Cancellation and stale witnesses follow the same return sequence even when a new live frontier no longer validates the operation. The existing mounted test expecting `Ready(true)` must change to explicit unavailable and must exercise bounded turns and cancellation through each of these boundaries.

The missing mounted owner remains unimplemented; no native compilation or lifecycle tests were run.
