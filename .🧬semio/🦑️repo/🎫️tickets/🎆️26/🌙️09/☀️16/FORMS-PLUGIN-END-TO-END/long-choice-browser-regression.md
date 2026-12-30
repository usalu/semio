# Browser regression for long choice values

The English and German Forms journeys now restore a form with two options that share a 512-byte prefix. The inputs come from the same neutral fixture used by the answering law. The journey picks the second value in a menu, activates both checkboxes by keyboard, checks their selected state and submits. The saved response must contain the complete second menu value and both distinct checkbox values.

Playwright discovered both new cases in 20261228T171444482Z-49994-250f6r and all 84 Chromium cases in 20261228T171514272Z-51206-gyzv4j. The packaged browser run is pending the current Forms build.
