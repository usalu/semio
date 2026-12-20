# Directory meter quote and Puzzle graph admission

The localized repository command `repo show project semio-hub-puzzle-component --json` terminated in run `20261220T065300750Z-13-7y3udf` with `Closed directory meter request required`, reference `f1559de5`. Native storage still sends `mode: "quote"` during owner admission. The directory meter and its closed schema rejected that mode. Two existing quote tests reproduced the error against live source.

The meter and schema again accept a quote. They check the measured partition usage, the retained reservations and the filesystem ceiling for the quoted charge. The quote leaves admitted bytes unchanged. The existing capacity diagnostics, validation and other request modes continue to apply. The SQLite-oracle quote suite, measured-meter, removal-only and directory-usage suites passed together with 30 tests and 347 assertions. Logs are `🗑️generated/dec20-directory-meter-red.log` and `🗑️generated/dec20-directory-meter-green.log`.

The immediate graph retry `20261220T065425654Z-13-hqbm7m` returned the same error from sealed implementation `f6b13a2a6833`. Capacity status showed exactly two live changes since that seal, the meter and its schema. `SEMIO_REPO_SEAL=promote repo capacity status` completed in run `20261220T065508893Z-13-w30n49` and promoted door `7bc7f66dc9bf`.

Graph run `20261220T065620750Z-13-lm10vk` passed the previous failure point. It found the root dependency receipt stale after a `package.json` input changed and proceeded to stage a fresh generation. The 70-second observation timeout cancelled that run during staging. The recorded cancellation reported zero completed binding changes and released its leases. No component target result was returned.

A separate dependency-image test pair returned three passes and two failures. The failures were in overflow-size reporting for a `recheck` request and a source assertion about the image growth call. The `quote` assertion in that removal-only fixture tests rejection by the port before it reaches the meter, and it passed.
