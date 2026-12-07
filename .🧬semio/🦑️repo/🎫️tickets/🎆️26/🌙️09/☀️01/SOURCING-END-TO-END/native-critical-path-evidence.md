# Native Critical Path Evidence

The wTazY4W native report recorded 965 successful units but no exact match for any of its 11,311 extern edges. For example, the final component names a Sourcing producer in its isolated output directory with a filename suffix derived from the owner directory, while the actual unit records a different compiler extra-filename suffix. Both identify the same directory and crate.

Telemetry now prefers exact same-pass matches, and otherwise marks a link as owner-inferred only when exactly one same-pass producer has the same output directory and crate stem and is available by the consumer start. Ambiguous, absent or time-inconsistent matches remain missing, and an unresolved path endpoint is labelled unknown. Each segment carries its evidence; report and units output expose coverage. The reconstructed graph also supplies the existing admission-priority estimate. The inference is not asserted as exact artifact identity.

A read-only recomputation of the existing run yields 35 segments spanning 3,044.665 seconds, with 0 exact, 11,311 inferred and 0 missing extern edges, plus 0 missing build-script links. An independent comparison with the captured Cargo unit graph confirmed all 32 compile-to-compile links in that chain by package, crate and target; the two links involving build-script runs were excluded from that check. This does not independently establish all 11,311 inferred links or prove an exact causal critical path.

The two focused tests passed with 22 assertions. Their language-neutral fixture is checked independently by SQLite and schema output by Ajv, including exact, inferred, missing, ambiguous, wrong-pass, missing build-script and impossible-timing cases. No native build was started.
