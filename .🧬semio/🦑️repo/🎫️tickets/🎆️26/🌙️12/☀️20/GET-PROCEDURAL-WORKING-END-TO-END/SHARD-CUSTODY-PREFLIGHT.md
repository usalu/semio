# Compiler shard custody preflight

Read-only observations on 2026-12-20 at approximately 07:52 UTC. No storage, configuration, mount or compiler process was changed.

The mounted compiler shard /Users/ueli/.l/3f08/x/p-16c1dec9/m reported 11.50 GiB total and 3.292 GiB available; the host workspace volume reported 228.274 GiB total and 34.059 GiB available. The previously documented 4 GiB maximum workspace plus 256 MiB admission margin would require 4.25 GiB if that admission path applies, about 0.958 GiB more than the observed shard free space. The writer route may instead use its actual allocation request; this snapshot does not establish a current refusal.

The shard growth policy documented in disk-custody-audit.md would require approximately 47.948 GiB host free for this host volume (17.5% floor plus 8 GiB reserve), approximately 13.889 GiB above the observed host free. The compiler source's owner-managed growth/drain protocol requires custody; lease status shows the pinned descriptor operation (PID 95989) holds the shard image shared and compiler-writer shared. Direct resize/detach during this work is not supported by this evidence. repo cache gc --dry-run is a documented read-only way to inspect loose-cache candidates; cache gc protects active leases and leaves Cargo-owned images to their owners. No documented command was found to grow this exact image under the active compiler's custody.

Lane metadata and lease status:
- p07f69d: the active Procedural component lane, frozen source cut 70a56c87cfe7, recorded 2.26 GiB, shared store/build and exclusive prototype custody held by PID 95989. It must remain untouched.
- qe7815f: same-session descriptor-emitter lane, recorded 3.19 GiB. Its log shows semio-plugin-describe finished successfully for the same source cut at 06:35 UTC. Its completed output may be required by the live descriptor flow; an absent lane-level holder in this observation is not proof of safe removal.
- q9d06cb: default-session repo CLI release lane, recorded 1.67 GiB. Ownership is outside the task session, and no idle/retirement proof was established.
- qf039de: another default-session repo CLI release lane, recorded 0.14 GiB, also without owner/retirement proof.
- q44483e and q7134ea: prior task-owned failed descriptor lanes after the authorized prototype/build-only cleanup, recorded approximately 8.6 MiB and 31.4 MiB respectively. Additional reclamation is small and not warranted without fresh exclusive custody.

Recorded lane sizes are historical measurements of whole lanes, not physically reclaimable bytes and not proof of current exclusive access. No additional candidate has both useful estimated yield and proven safe custody.


## Retry preflight after component failure

At the read-only sample, compiler shard `/Users/ueli/.l/3f08/x/p-16c1dec9/m` reported 2,449,100,800 bytes available. Lane `p07f69d` belongs to this task’s session, targets `semio-hub-procedural-component`, is bound to source snapshot `70a56c87cfe7`, records 3,931,400,016 bytes and a future hold. Preserve this warmed lane and snapshot. Its class history records a 4,761,426,898-byte cold attempt; no measured warm write bound is established.

`--minimum-lane-free` is an explicit supported positive reservation, but cannot lower learned admission: the native ledger sets `reserved = max(learned.reserved_bytes, requested minimum)` and the argument schema states measured compiler/staging requirements still apply. No supported reduced-floor shortcut was demonstrated. The writer route and image admission are separate gates; neither a host snapshot deletion nor loose-cache reclamation proves additional free blocks inside the mounted shard.

The same-session prior emitter lane `qe7815f` records 3,426,951,384 bytes and an older last-use timestamp; it is only a potential owner-mediated reclamation candidate. The repository lease snapshot showed no compiler holder at the instant sampled but does not prove its native Cargo locks or file handles are idle, nor guarantee the recorded size remains physically reclaimable. No lane, snapshot or image was removed. A general collector dry-run was canceled before it returned a plan; no reclamation estimate can be claimed from that attempt.
