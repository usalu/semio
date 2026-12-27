# Raster second-wave source review

The December 23 backlog is a plan, not evidence that a feature is missing. This bounded review did not run the browser or compile the current source.

- Brush presets have an implementation for named saved settings, built-ins and pressure options in `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🖌️paint-tools/🖊️presets/🦀️.rs`; next/previous commands are in `✏️editor/🎮️commands/🔭️view/🖊️brush-presets/🦀️.rs`. Browser save, choose and delete remain unverified here.
- The framework history panel is declared and covered by `✏️editor/🧪️tests/🔬️unit/⏪️history-panel/🦀️.rs`. Browser behavior remains unverified.
- The recorded December 25 full browser acceptance observed magic eraser, zoom tool selection, rectangle and ellipse selections, and free transform handles; it did not establish precision or complete zoom gestures. See `site-acceptance-full-2026-12-25.md`.
- The same run observed filter amount fields reverting to zero, tool switching racing gestures, a blur trap, and cancellation stalls. These are concrete release blockers, but their owners and current status require further tracing and fresh verification.

No genuinely missing, small React-only feature was confirmed. Do not mount second-wave work until the green-base gate stated in the backlog is met. A source-name or isolated declaration is not evidence that either host implements the whole workflow.
