# Warden calm flap admission

The Warden state writer previously counted historical repeated suspensions throughout the full flap window even after the host had returned to calm, no admission cooldown or decision hold remained, and no subject remained suspended. Both existing readers sum `suspended.length + flapped`, so such a state can make the native gate report `warden-held` until old history expires despite the current Warden state being calm.

The state writer now always publishes recent real resumptions as held and includes historical repeated suspensions while the level is guard or danger or a decision/admission cooldown hold is active. The underlying suspension history and its damping use are unchanged; the direct suspended count, memory pressure logic, reserve and cooldown are unchanged. No Warden restart was forced.

The neutral fixture and SQLite oracle passed 21 assertions for calm history, fresh resumption and its boundary, guard, danger, explicit cooldown, expired history and duplicate counting; the existing held-subject reader was checked against the result. A separate existing gate test could not load because it imports `hostWardenUncoveredPressureV1`, which is not exported by the current Warden source; no gate or unrelated Warden API was changed.

Follow-up: the native gate and authored `UncoveredPressure` schema require monitored work to wait at warn or critical when there is no fresh enforcing Warden. The missing TypeScript export now implements that rule using the same schema; state freshness also rejects negative, fractional, unsafe or future timestamps. The TypeScript queued and retained-background gate paths use the same check and existing localized messages. A configured machine directory uses its Warden state; an explicitly isolated gate without a Warden port retains its own queue policy. This does not start or restart a Warden on behalf of an isolated directory.

The shared native/SQLite admission vectors, actual TypeScript gate wait/admit check, and existing Warden hold suite passed: 10 tests, 127 assertions. No Rust build was run. The previously missing export is now resolved.
