# File cancellation localization

The shared canonical type and English and German content-host catalogs gained ui.host.fileCancelling through concurrent work. The existing FileAnswerField uses it in its polite live status during cancellation, with the selected filename.

Added language-neutral vectors for both locales and terminology tiers, plus an i18next interpolation oracle. The locale totality test passed: 3 tests and 616 assertions.

The ticket-local file-answer-runtime.cjs mounts the actual FileAnswerField in Chromium in each locale, selects model.png and activates Cancel while a transfer promise is pending. The polite status announces the expected localized text and filename in both cases. Transfer, byte extent and icon ports are test doubles; this validates the mounted status behavior rather than the transfer implementation.
