# Mobile Layout touch acceptance

The desktop journey hardcodes a wide viewport and uses the keyboard to open its command palette. The [mobile journey](./pages-mobile-touch-journey.mjs) uses a fresh 390 × 844 Chromium context and uses touch for every control. The [neutral fixture](./layout-touch-acceptance.json) defines the Demo pages, rectangle fill and minimum observable Preview change.

The Layout edit mode declares separate Blueprint and Preview windows with independent page measures. The probe taps the Blueprint dock tab and its `layout-blueprint/page` combobox, then taps the Page 2 listbox option. It checks the Blueprint publishes Page 2 while Preview still publishes Page 1. It independently moves Preview to Page 2 and captures its settled paint. Demo Page 2 has no authored frames.

The shared mobile dock exposes `ui.mobilePanel.toggle`, the `framework.category.command` branch, and its `command.category.document` leaf. The command tree's Add Frame row opens the same form as desktop search. The probe chooses Rectangle, taps Execute, and closes the mobile panel. By leaving the page field unfilled, it exercises Layout's normal dispatch into the focused Blueprint page. It returns to Preview and uses Sharp to count newly painted pixels matching the rectangle fill. This avoids credit for chrome changes or isolated navigation state. The probe records before and after images and a stage report inside the ticket's generated directory.

```text
repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light --language=en bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/pages-mobile-touch-journey.mjs' http://127.0.0.1:<port>/
```

Node parsed the probe (`20261227T115553588Z-24717-g4ikcj`). The Sharp oracle passed exact fill, tolerated fill, no change, wrong color and shape mismatch cases (`20261227T115553591Z-24718-3dwufb`). No Chromium was launched during the native release. The touch route and visible mobile tab selectors remain subject to the live browser run.
