# Blind Pilot Volume Diagnosis

The exact pointed bore and the drill planner both specify a cylindrical depth plus a conical tip with one-third cylinder-equivalent volume. The original timber pilot gate measured input and output world-space B-Rep volumes independently and subtracted them; large translated coordinates can magnify numerical cancellation. This is a plausible cause, not yet a confirmed root cause.

The live gate now translates both closed bodies by the same certified stock origin before measurement. Its prior absolute/relative tolerance is unchanged; temporary bodies are disposed even on error. A refusal reports the measured and expected removal and origin. The native `blind_pilot_volume_is_translation_invariant` law independently records original and translated world and local measurements against the same formula and tolerance. Both changed Rust files pass the pinned formatter parser. The managed native result is pending.
