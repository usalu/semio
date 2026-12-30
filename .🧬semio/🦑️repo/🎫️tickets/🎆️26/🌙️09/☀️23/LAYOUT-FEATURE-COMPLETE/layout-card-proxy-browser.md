# Chromium acceptance for exact linked Card proxies

Use the fresh next-live Pages package. Run from the repository root:

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/pages-proxy-cards-journey.mjs' '<fresh Pages package>' proxy-cards
```

[The journey](pages-proxy-cards-journey.mjs) uses the existing static-site host, Playwright Chromium, the existing Layout download waiter and linked-palette screenshot oracle. It runs these application paths through the public UI:

1. Open a blank Layout and use **Export JSON** for the current wire envelope. Fill its two Image Card frames and their original page layer with [the neutral fixture](layout-card-proxy-source-alias.json). Select Layout’s **Import File…** and supply the resulting JSON through its actual file chooser. After both authored frame rows appear, re-export JSON and compare the retained Cards, exact source URLs, shared Original address and missing state.
2. On the active **Blueprint** Canvas2d host, capture the canvas before any additional placement. Decode red and blue center pixels from the separate regions independently. Each requires at least 12 matching pixels and must have its expected horizontal ordering. The equal-length, equal-suffix PNG pair has one shared Original address and identical card contents/sizes; the historical sampled cache returns the same image for both. It consequently fails the first screenshot checkpoint.
3. With the Blueprint focused, press **H** and pan by physically dragging 68 × 42 CSS pixels. Both color centers must translate by the measured amount within 10 pixels. Requiring measured geometry excludes a static repaint. The separate image placeholders do not yet exist during either card-paint checkpoint.
4. Toggle **H** off, open Catalogue and drag each existing link from its authored transfer handle onto the real Blueprint below the card locations. Confirm both exact link IDs in the newly added Image frames through **Export JSON**, and confirm the document still has two links. The placement leg exercises linked-asset custody and reuse through physical pointer interactions.

## Why this ingress

The authored OS-file `importFile` port uses `picturePreviewV1`, which retains the exact tiny PNG data URLs, and the Original keeper, which gives each upload a distinct content address. Two ordinary file uploads therefore cannot force the same historical cache key. The public JSON importer admits the exact same-address records without changing the app, bypassing normal event dispatch, stubbing the store, or using a local source cut as the served output. The fixture marks the Original unavailable with `state: "missing"`. Image Cards still use the embedded URLs whereas Original lookup is disabled; the subsequent physical linked placements produce ordinary Image placeholders as intended for that state. Those placements are verified by exact exported identities. Proxy pixel correctness is required only for the two imported Cards before placement. This journey does not cover platform-level OS file-drop automation, Original byte storage or replacement of a proxy in an already-open individual link through a relink control.

## Verification

Run the same script with `--oracle` to validate the focused pixel geometry without serving a package or starting a browser. Run `20261227T141022495Z-16173-m0tsta` passed the Sharp decoder and synthetic image composites for valid distinct colors and translated colors, and rejected the aliased red/red and static repaint cases. The Chromium journey has not yet been executed while the release build is active.
