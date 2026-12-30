# Pinned release acceptance gap

`run-pinned-pages-acceptance-dec30.py:36` runs EN Chromium offline smoke with eviction recovery, DE WebKit smoke, and an EN Chromium zoom-detail journey. It does not run the existing opt-in two-tab local-first handover journey. `draw-two-tab-release-journey-dec30.md` records that this journey creates and saves a layer, opens a follower on the same origin, takes over, verifies the former owner becomes a viewer, saves another layer and reloads both. Its refusal and helper fixtures passed; the positive journey has not run on the fresh candidate.

Once the existing candidate is verified and served on loopback, the supported runner accepts:

```text
repo capacity run --memory=1280 -- repo tools exec --light node -- '✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs' --serve <candidate-origin> --locale en --output <fresh-ticket-generated-directory> --journey tabHandover --release-version <candidate-version> --blank-start
```

Set `PLAYWRIGHT_BROWSERS_PATH` to the provisioned repository browser cache as the pinned watcher does. The runner validates production version and entry, including the second tab; it does not accept a manifest SHA-256 flag. Independently validate the exact candidate manifest digest with the Pages pin helper against the same served candidate before invoking this runner. The existing pinned watcher does not invoke this command; no new browser or build was started by this audit.
