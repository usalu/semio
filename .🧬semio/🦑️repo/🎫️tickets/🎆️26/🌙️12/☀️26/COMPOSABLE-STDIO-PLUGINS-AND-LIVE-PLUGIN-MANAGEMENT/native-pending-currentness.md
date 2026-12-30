# Native pending-offer currentness

A pending group could continue to be advertised after its selected model head or declared roster changed. The renderer would then perform receipt checks and compiler preflight against an obsolete group before its eventual accept-time currentness check returned 409. This was not an unsafe acceptance, but needlessly retained and processed the old whole-roster group while newer work waited.

The authenticated offer path now rechecks the held artifact group and the exact current roster plus model heads before advertising. A superseded or invalid candidate is withdrawn through the exact pending-owner path; a new head or roster bypasses the rejected-candidate retry delay. The accept path retains its separate final check. If another request accepts the exact offer before an in-flight advertising check finds it superseded, the pending-owner comparison preserves that accepted lease.

The real TCP broker proof failed before the change with 200 instead of 409 when the head changed. It now passes changed head, changed consumed-topic roster, immediate fresh offer, and supersession racing a successful acceptance. The neutral status/custody rows are checked with SQLite. The prior invalidation, retry, 256-group capacity and cleanup cases also pass. Scoped `repo limits` passed. No native compiler or mounted renderer test ran.
