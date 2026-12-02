# Motion Engine Audit

The shared frame schedule previously rounded duration × requested fps but sampled at the requested rate. Cast export redistributed loop frames while PNG and video export did not; non-loop exports could omit or overshoot the final pose. The horse walk (0.95 s at 30 fps) and pigeon take-off (0.72 s at 30 fps) demonstrate exposure.

Frame scheduling now chooses the nearest whole interval count, distributes the samples across the exact duration, and exposes the resulting effective frame rate. A looping schedule wraps after its final interval; a one-shot includes its endpoint. The same schedule feeds cast, PNG and video export. Extremely short clips retain at least one interval.

Regression vectors use language-neutral JSON and compare interpolation times independently against three.js MathUtils.lerp. The new tests failed against the original implementation before the fix. Existing continuity and planted-foot tests cover the separate contact integrator; this audit did not establish a systemic contact defect.

The React viewer clock already wraps or clamps its continuous time at the exact clip duration. Its figure hook instead sampled `floor(time × fps) / fps`, so a one-shot ending within a frame, such as pigeon take-off, stopped at 0.7 s rather than 0.72 s. The clock now notifies at the endpoint even if its frame number did not change, and the hook renders the exact end time.

Validation: the shared playback-clock suite passed all four tests, and the long-level frame-timing suite passed all eight tests, including independently decoded MP4 and WebM. Focused typechecking passed. The ordinary frame-timing run exceeded its 15-second budget; the long-level run succeeded.

The React clock determinism suite passed all nine tests, including the fractional one-shot endpoint. Normal schedules whose requested rate divides the duration retain their original rate and frame times. No systemic contact fault was established; contact handovers and authored step motion remain asset-specific audit concerns.
