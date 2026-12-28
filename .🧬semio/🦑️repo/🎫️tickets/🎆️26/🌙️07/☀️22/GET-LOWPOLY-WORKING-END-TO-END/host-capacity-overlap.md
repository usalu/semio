# Overlapping physical charges in the release build queue

At 03:09 UTC the capacity report credited 4,617 MB to the explicit `workspace:components` process and 3,722 MB to a separate `unadmitted-run` grant. The latter is the Nx child process tree under the same workspace build. The verified process chain is 98723 → 93960 → 88529. Both grants were marked active on the same host boot, and the child grant booked 1,536 MB as additional warden admission. The host showed negative headroom while the Lowpoly release, native diagnostic, renderer link and browser were all queued.

The gate's current full-tree sampler excludes attached graph-plan roots. It does not exclude the main process roots of independently charged descendants. The adopted-grant accounting matches exact process births rather than ancestors. The warden also has a growth-claims path that can book additional retained headroom for a child exceeding the grant it inherits.

The physical process observations should count each subtree once when its ancestry and lifetime are proven on the same host boot. A correction must preserve separately booked growth and leave ambiguous or stale process identity conservative. Subtracting separately recorded aggregate totals from an older observation would be unsafe. Sampling has a stable before/after resident-tree law and a priced-subtree exclusion hook. Neither is currently used for this pair of grants.

No active job or capacity record was modified as part of this investigation. The native fallback is still waiting for a grant. The earlier stale-daemon dry run timed out with no cleanup reply.

## Evidence

- `repo capacity status --json --charges` showed both credits and the distinct reservations. `repo capacity status --json` identified `unadmitted-run`, the shared boot and the exact process starts.
- `ps` ancestry is recorded in managed run `20261227T024627322Z-5299-0i2732`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts:737` and `📏️decision/👁️observation/🟦️.ts` cover measurement and exact tree credits.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts:698` shows the additional growth-claim path.

## Safety boundary and parent-growth route

The gate's observeAll samples and publishes the parent's footprint asynchronously. Merely adding the independently granted child to its excluded PID set is not safe: that child grant may disappear, move, or go stale after sampling while the parent's excluded observation remains published. ObservedTreeV1 stores only the owner's pid/start/boot, amount and opaque scope hash; its decision-time consumers cannot establish that the exact excluded child still has a valid separately credited observation. stableResidentTreeMegabytesV1 checks stable process births and ancestry across two process-table samples but does not bind that result to the later ledger decision or keep a dependent child grant alive.

The existing declareHostCapacityNeedV1 marker is read only when the holder finishes, for learning subsequent estimates; it does not request live growth. growInPlace/placeInPlace exist only as private closures on the holder's HostCapacityHandleV1. The warden's claimGrowthWardenV1 and growClaims choose the overgrown subject and invoke admit on that subject; admitUnadmittedTreeV1 admits an independent unadmitted-run grant. The existing external need marker is therefore not a sanctioned live parent-growth API.

A safe source correction requires a holder-consumed, owner-authenticated growth request and acknowledgement scoped to the exact original grant identity (grant id, boot, owner birth), the child's stable identity and verified ancestry. The holder must use its existing serialized in-place growth queue and the ordinary capacity policy. Keep separately booked growth and conservative overlap until the original grant actually acknowledges the transferred reservation; recheck both process births, ancestry and grant custody at handover, and retain or restore the shadow claim on stale or failed acknowledgement. Separately, any decision-time subtree partition needs a coherent generation or a validated dependent observation set rather than a PID-only opaque scope. Test missing/replaced owner or child, grant expiry during sampling/handover, reparenting, refused growth, and concurrent demands against a language-neutral fixture and independent oracle. No capacity source, grant, signal, or cap was changed in this investigation.
