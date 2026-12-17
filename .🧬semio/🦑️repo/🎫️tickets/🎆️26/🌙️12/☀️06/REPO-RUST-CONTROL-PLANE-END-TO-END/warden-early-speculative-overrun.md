# Warden early action on speculative overruns

The background promotion admitted by the new refresh worker is speculative. Previously a verified speculative job could already be well over its grant while the host was warning, and the termination ladder could wait for danger. The Warden now ends one such overrun at warning or when available memory reaches its guard line. It uses the established grant-overage tolerance. It checks the grant's recorded process start, applies the decision to the direct grant root, and excludes a tree containing a separately granted foreground job. Protected and interactive scopes are excluded. Pending relief suppresses a duplicate action.

The grant test now constructs a valid batch row with a speculative ladder sidecar, matching the gate’s current schema. An unchecked inline priority does not create speculative authority.

- Red, before application: two warning/low-headroom cases failed to end the overrun and the verified grant root was unmarked. Run 20261217T083904879Z-72818-8cqc5w.
- SQLite independently matched eight policy vectors. Run 20261217T083904880Z-72819-9mly2x.
- Twenty-six Warden tests passed, including fake process table checks through the entire loop. Enforce mode sent termination to the speculative parent and child, observe mode sent no signals, and the independent foreground tree stayed out of both signal sets. Run 20261217T084242723Z-78218-kl33dz.

Live status in run 20261217T084348035Z-79602-q9cug0 still reported PID 15566, code db50720e3441181e and a fresh calm tick. The live 45-path source inventory hashed to 515a8a096aa31f60. Current source differs from the active Warden. The HEAD inventory contained 44 paths, with the pressure-checkpoint module the new path. A parent using the earlier path set and a successor using the newer set can compute different digests even when looking at the same live tree. This mismatch is possible under the existing handshake and has not been attributed to the actual live successor attempt. No production memory stress or Warden restart was performed.

[Original observed promotion overrun](promotion-memory-cancellation-0825.md) · [Capture custody bounds](sealed-capture-custody.md)
