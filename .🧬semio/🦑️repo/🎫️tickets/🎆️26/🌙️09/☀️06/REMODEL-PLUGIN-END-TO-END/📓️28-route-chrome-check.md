# Route and chrome focused checks

The German transliteration fixture showed that a window-owned row named `Tür öffnen` was missing for `Tuer`: the admission pass folded aliases but not the displayed label. The window-search filter now applies the existing folded name scorer to the displayed label as well. The original neutral fixture verifies the row and its confirmation behavior.

The utility grouping test now uses the supported `de` locale: the manifest label owner requires exact `en` or `de` rather than implicitly selecting a language for `de-CH`. The window-measure fixture expects the existing wider `min-w-6` checkbox wrapper instead of the former `min-w-tiny`.

Focused Vitest results: route-and-chrome and utility grouping 14/14; original WindowSearch and Panel 51/51; focused search/panel ownership 5/5; window measure controls 10/10. No browser or full build was run.

The concurrent regeneration restored `catalogueState` to the generated WindowEngagementControl union, matching both the Rust declaration and projection. An earlier intermediate check raced that regeneration; the regenerated file was not modified here.
