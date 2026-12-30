# Timeline endpoint and keyboard scrubbing

The mounted animation transport could not seek to the end of clips whose duration is not on its 1/30-second slider grid. In particular, End and ArrowRight on a 0.01-second clip stayed at zero, and End on a 1.01-second clip stopped at 1.0 seconds. The original three mounted cases failed before the change.

The transport supplies the exact positive clip duration as a Slider snap value. This retains the existing grid and gives both keyboard and pointer slider calculations the exact endpoint. The fixture and mounted regression exercise the real transport store, Slider and accessible control; they check short and off-grid ends, ordinary frame stepping, reverse and Home, accessible value, and retained focus. Camera-controls ownership is separate and unchanged.

Validation: ticket timeline.vitest.ts via repo tools exec --light vitest: 6 passed. Adjacent rig transport and stage via repo tools exec --light bun test: 17 passed, 170 assertions. These are focused jsdom and native JavaScript tests, not a release-browser run.
