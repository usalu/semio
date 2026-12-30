# SVG browser acceptance

The `50b-svg-export` scenario loads BESTEST 600, enters File > Export model in English and German, checks the selected and first offered IDF format, selects SVG, and checks the downloaded XML with jsdom's independent XML parser for finite, distinct polygon vertices. It checks each localized keep-model notice.

After serving a newly staged Energy release at a URL with `?plugin=energy`, run from the workspace root:

```sh
ENERGY_URL='http://127.0.0.1:6106/?plugin=energy' ENERGY_OUT=svg-export repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/acceptance/run.ts' svg-export
```

The runner also selects its startup and final scenarios. Reports and downloads are under the ticket's `🗑️generated/svg-export`. The current local Pages release predates this export; no browser runtime pass is claimed. Bun's build parser accepted the scenario with external packages on 2026-12-27.

The mounted media producer binds the original request snapshot and operation identity, emits SVG pages as `image/svg+xml`, and checks cancellation before production and transfer. The browser's claimed-download route checks its owner around transport and before closing the sink. These are source observations, not a runtime proof. The acceptance validator formerly accepted malformed coordinate pairs when another polygon was valid; it now parses all polygons and validates the viewport, finite bounded coordinates, and a nonzero-area face. The independent malformed-XML and geometry cases passed via:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/acceptance/svg-geometry.test.ts'
```

Run `20261228T032124299Z-96529-o393hi` passed. The staged browser test remains unrun.
