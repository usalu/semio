# Canary Wait Units

The canary verdict's `seconds` field is already seconds: the canary decision converts milliseconds by dividing by 1,000. The native replica daemon passed that field to the text formatter after multiplying by 1,000, while the formatter labels it seconds. Thus the observed `306000 s` message represents a computed wait of 306 seconds, not evidence of an 85-hour rollout delay. Blocker `g1-m12-1032` was based on that misleading message.

The daemon call now passes the seconds unchanged. This corrects the displayed reason only; it does not change the canary schedule or prove readiness. A targeted Cargo check was started for `semio-framework-replica-daemon` and had not finished at the time of this note.
