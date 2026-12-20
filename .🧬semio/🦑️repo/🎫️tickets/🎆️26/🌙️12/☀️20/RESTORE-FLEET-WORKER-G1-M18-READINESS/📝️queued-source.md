# Queued Source Update

Read-only inspection of `.cache/f/state.ckp`, using the checkpoint layout documented in `🔁️replica/💾️state/🧬️schema/🔣️.json`, found 26,397 queued rows in generation 3530. The queued rows included `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` (queue row 18,649). Thus the pending replica work specifically includes the source file whose busy-promotion behavior failed its tests, and editing that file before the queued winner is applied risks overwriting remote work.

The worker-status implementation was not among those checkpoint queue rows. This alone does not establish that it is current: the checkpoint is a point-in-time view, journal events can arrive afterwards, and the claim query was incomplete. Recheck the active queue and claims after catch-up before editing either file.
