# Mounted replay adapter

The mounted adapter connects Begin, Append and Seal to the funded ingress owner, settles retained effects through the existing original-effect helper, and validates the operation and generation before advancing cancellation. It responds to a paid append setup with `Appended(0)` and leaves an unfunded turn pending. Poll, Read and Acknowledge retain the ingress's typed refusal while exact original evidence is unavailable; they do not publish coverage.

The adapter source SHA-256 is `d8947309c8d7574647398069c88ce72d6317e71b56bcae78abf91afca4221e42`. The ingress implementation was not yet present when this report was written. No compiler, mounted test, or browser run was performed, so neither the adapter signatures nor lifecycle behavior are verified. Integration must also verify cancellation and close over transferred retirement owners.
