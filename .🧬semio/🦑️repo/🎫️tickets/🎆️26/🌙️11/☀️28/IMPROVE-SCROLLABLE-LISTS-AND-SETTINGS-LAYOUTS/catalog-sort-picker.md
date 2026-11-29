# Catalog Sort Picker

Playwright ran the live Staffage catalog in Chrome. At 1200 × 680 in English, the opened option row was 61 CSS pixels wide. At 390 × 800 in German with mobile and touch emulation, the opened option row was 90 CSS pixels wide. Both pickers stayed inside the viewport and exposed all five sort options.

The desktop test selected Category with the keyboard. The phone test opened Filter, opened Sortieren nach, and selected Kategorie by tapping. Both actions updated the catalog URL to `sort=category`.

```sh
repo tools exec node -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/IMPROVE-SCROLLABLE-LISTS-AND-SETTINGS-LAYOUTS/compact-selects.cjs" http://127.0.0.1:6071
```
